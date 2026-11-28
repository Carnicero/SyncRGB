/// 화면 가장자리에서 LED 색상 추출 — SyncLight 호환 파이프라인
///
/// 처리 흐름:
/// 1. 화면을 cols×rows 그리드로 나눠 각 셀 평균 색상 계산
/// 2. 가장자리 셀 추출 (상/우/하/좌)
/// 3. LED 개수에 맞게 보간하여 매핑
/// 4. 방향 반전
/// 5. 시간축 스무딩 (최근 N 프레임 평균)
/// 6. 채도 부스트 (HSL 기반)
/// 7. 광량 압축 (R+G+B > 255 → 정규화)

use std::collections::VecDeque;

/// 그리드 셀 색상
#[derive(Clone, Copy, Debug)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

impl Rgb {
    fn is_black(&self, threshold: u8) -> bool {
        self.r < threshold && self.g < threshold && self.b < threshold
    }
}

/// 화면 비율에 따른 그리드 크기 결정 (SyncLight: getAspectRatio)
fn aspect_grid(width: u32, height: u32) -> (u32, u32) {
    let ratio = (width as f32 / height as f32 * 10.0).floor() / 10.0;
    let r_16_9 = (16.0_f32 / 9.0 * 10.0).floor() / 10.0;
    let r_16_10 = (16.0_f32 / 10.0 * 10.0).floor() / 10.0;
    let r_21_9 = (21.0_f32 / 9.0 * 10.0).floor() / 10.0;
    let r_4_3 = (4.0_f32 / 3.0 * 10.0).floor() / 10.0;

    if (ratio - r_16_9).abs() < 0.05 || (ratio - r_21_9).abs() < 0.05 {
        (16, 9)
    } else if (ratio - r_16_10).abs() < 0.05 {
        (8, 5)
    } else if (ratio - r_4_3).abs() < 0.05 {
        (4, 3)
    } else {
        (16, 9) // 기본값
    }
}

/// BGRA 프레임을 cols×rows 그리드로 나눠 각 셀 평균 색상 계산
fn capture_grid(data: &[u8], pitch: u32, width: u32, height: u32, cols: u32, rows: u32) -> Vec<Rgb> {
    let cell_w = width / cols;
    let cell_h = height / rows;
    let step = 4u32.max(cell_w / 8).max(cell_h / 8); // 다운샘플링

    let mut grid = Vec::with_capacity((cols * rows) as usize);

    for row in 0..rows {
        for col in 0..cols {
            let x0 = col * cell_w;
            let y0 = row * cell_h;
            let x1 = ((col + 1) * cell_w).min(width);
            let y1 = ((row + 1) * cell_h).min(height);

            let mut r_sum = 0u64;
            let mut g_sum = 0u64;
            let mut b_sum = 0u64;
            let mut count = 0u64;

            let mut y = y0;
            while y < y1 {
                let mut x = x0;
                while x < x1 {
                    let offset = (y * pitch + x * 4) as usize;
                    if offset + 2 < data.len() {
                        b_sum += data[offset] as u64;
                        g_sum += data[offset + 1] as u64;
                        r_sum += data[offset + 2] as u64;
                        count += 1;
                    }
                    x += step;
                }
                y += step;
            }

            if count > 0 {
                grid.push(Rgb {
                    r: (r_sum / count) as u8,
                    g: (g_sum / count) as u8,
                    b: (b_sum / count) as u8,
                });
            } else {
                grid.push(Rgb { r: 0, g: 0, b: 0 });
            }
        }
    }

    grid
}

/// LED count per strip edge. Order: left, top, right, bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EdgeLeds {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl EdgeLeds {
    pub fn total(&self) -> u32 {
        self.left + self.top + self.right + self.bottom
    }
}

/// Resolve the per-edge LED counts.
/// - If the user set explicit counts (any non-zero), they are used as-is
///   (bottom is ignored in 3-edge mode).
/// - Otherwise `lamp_count` is split in proportion to the screen's physical
///   edge lengths (width for top/bottom, height for the sides).
///   The old code split it by *grid cells* (16x9 even on 21:9 screens),
///   which gave the sides too many LEDs on ultrawide monitors and pushed
///   colors around the corners.
pub fn resolve_edges(requested: EdgeLeds, lamp_count: u32, edge_number: u8, width: u32, height: u32) -> EdgeLeds {
    let four = edge_number >= 4;
    let mut req = requested;
    if !four {
        req.bottom = 0;
    }
    if req.total() > 0 {
        return req;
    }
    if lamp_count == 0 || width == 0 || height == 0 {
        return EdgeLeds::default();
    }
    let (w, h) = (width as f64, height as f64);
    let perimeter = 2.0 * h + w + if four { w } else { 0.0 };
    let side = ((lamp_count as f64) * h / perimeter).round() as u32;
    let side = side.min(lamp_count / 2);
    let rest = lamp_count - 2 * side;
    let (top, bottom) = if four { (rest - rest / 2, rest / 2) } else { (rest, 0) };
    EdgeLeds { left: side, top, right: side, bottom }
}

/// Resample one edge (list of cells) to `n` LEDs, by cell center.
fn resample(cells: &[Rgb], n: u32) -> Vec<Rgb> {
    if n == 0 {
        return Vec::new();
    }
    if cells.is_empty() {
        return vec![Rgb { r: 0, g: 0, b: 0 }; n as usize];
    }
    let src = cells.len() as f32;
    (0..n)
        .map(|i| {
            let idx = ((i as f32 + 0.5) * src / n as f32) as usize;
            cells[idx.min(cells.len() - 1)]
        })
        .collect()
}

/// Pick the outermost line of cells; if it is all black (letterbox /
/// pillarbox), use the next line inward. Previously only top/bottom had
/// this fallback.
fn pick_line(outer: Vec<Rgb>, inner: Vec<Rgb>, threshold: u8) -> Vec<Rgb> {
    if outer.iter().all(|c| c.is_black(threshold)) { inner } else { outer }
}

/// Extract the colors for each LED in physical strip order.
///
/// Edges are read in screen coordinates:
///   top / bottom: left -> right, left / right: top -> bottom.
///
/// Strip order:
///   normal  (starts bottom-left, clockwise):
///       left (bottom->top), top (left->right), right (top->bottom), [bottom (right->left)]
///   reverse (starts bottom-right, counter-clockwise):
///       right (bottom->top), top (right->left), left (top->bottom), [bottom (left->right)]
///
/// BUG FIXED: the original reverse branch also reversed the left edge,
/// so the whole left side came out upside down in "Right -> Left" mode.
fn extract_led_colors(grid: &[Rgb], cols: u32, rows: u32, edges: EdgeLeds, edge_number: u8, reverse: bool) -> Vec<Rgb> {
    let th = 10u8;
    let cell = |c: u32, r: u32| grid[(r * cols + c) as usize];
    let row = |r: u32| -> Vec<Rgb> { (0..cols).map(|c| cell(c, r)).collect() };
    let col = |c: u32| -> Vec<Rgb> { (0..rows).map(|r| cell(c, r)).collect() };

    let top = pick_line(row(0), row(1u32.min(rows - 1)), th);
    let bottom = pick_line(row(rows - 1), row(rows.saturating_sub(2)), th);
    let left = pick_line(col(0), col(1u32.min(cols - 1)), th);
    let right = pick_line(col(cols - 1), col(cols.saturating_sub(2)), th);

    let mut top = resample(&top, edges.top);
    let mut bottom = resample(&bottom, edges.bottom);
    let mut left = resample(&left, edges.left);
    let mut right = resample(&right, edges.right);

    let mut out = Vec::with_capacity(edges.total() as usize);
    if !reverse {
        left.reverse();
        out.extend(left);
        out.extend(top);
        out.extend(right);
        if edge_number >= 4 {
            bottom.reverse();
            out.extend(bottom);
        }
    } else {
        right.reverse();
        out.extend(right);
        top.reverse();
        out.extend(top);
        out.extend(left); // already top -> bottom
        if edge_number >= 4 {
            out.extend(bottom); // already left -> right
        }
    }
    out
}

/// 색상 추출기 — SyncLight 호환
pub struct ColorExtractor {
    cols: u32,
    rows: u32,
    lamp_count: u32,
    gamma: f32,
    saturation: f32,
    light_compression: bool,
    reverse: bool,
    edge_number: u8,
    edges_requested: EdgeLeds,
    edges: EdgeLeds,
    frame_size: (u32, u32),
    history: VecDeque<Vec<(u8, u8, u8)>>,
    smoothing: bool,
}

const SMOOTHING_FRAMES: usize = 10;

impl ColorExtractor {
    /// 설정 변경 시 파라미터 업데이트 (자동 적용)
    pub fn update_config(
        &mut self,
        lamp_count: u32,
        gamma: f32,
        saturation: f32,
        light_compression: bool,
        smoothing: bool,
        reverse: bool,
        edge_number: u8,
        edges_requested: EdgeLeds,
    ) {
        if self.lamp_count != lamp_count
            || self.edges_requested != edges_requested
            || self.edge_number != edge_number
        {
            self.lamp_count = lamp_count;
            self.edges_requested = edges_requested;
            self.cols = 0; // force layout/grid recompute
            self.history.clear(); // LED count may change; old frames would misalign
        }
        self.gamma = gamma;
        self.saturation = saturation;
        self.light_compression = light_compression;
        self.smoothing = smoothing;
        self.reverse = reverse;
        self.edge_number = edge_number;
    }

    pub fn new(
        lamps_amount: u32,
        _sample_width: u32,
        gamma: f32,
        saturation: f32,
        light_compression: bool,
        smoothing: bool,
        reverse: bool,
        edge_number: u8,
        edges_requested: EdgeLeds,
    ) -> Self {
        Self {
            cols: 0,
            rows: 0,
            lamp_count: lamps_amount,
            gamma,
            saturation,
            light_compression,
            reverse,
            edge_number,
            edges_requested,
            edges: EdgeLeds::default(),
            frame_size: (0, 0),
            history: VecDeque::with_capacity(SMOOTHING_FRAMES + 1),
            smoothing,
        }
    }

    /// BGRA 프레임 데이터에서 각 LED의 색상 추출 (전체 파이프라인)
    pub fn extract(&mut self, data: &[u8], pitch: u32, width: u32, height: u32) -> Vec<(u8, u8, u8)> {
        // 1. Layout + grid size (first frame, config change or resolution change)
        if self.cols == 0 || self.frame_size != (width, height) {
            self.frame_size = (width, height);
            self.edges = resolve_edges(self.edges_requested, self.lamp_count, self.edge_number, width, height);
            // One cell per LED along each edge (at least the old 16x9 grid),
            // so every LED samples its own stretch of the screen.
            let (gc, gr) = aspect_grid(width, height);
            self.cols = gc.max(self.edges.top).max(self.edges.bottom).min(width.max(1));
            self.rows = gr.max(self.edges.left).max(self.edges.right).min(height.max(1));
            self.history.clear();
            log::info!(
                "LED layout L{} T{} R{} B{} | grid {}x{} ({}x{})",
                self.edges.left, self.edges.top, self.edges.right, self.edges.bottom,
                self.cols, self.rows, width, height
            );
        }

        // 2. Screen -> grid cell averages
        let grid = capture_grid(data, pitch, width, height, self.cols, self.rows);

        // 3-4. Edge colors, resampled per edge, in strip order
        let mapped = extract_led_colors(&grid, self.cols, self.rows, self.edges, self.edge_number, self.reverse);

        // 5. Raw RGB 반환 — 채도/광량압축/convertToBlack 등은
        //    sender_loop에서 원본 SyncLight 동일 순서로 처리
        let processed: Vec<(u8, u8, u8)> = mapped
            .iter()
            .map(|c| (c.r, c.g, c.b))
            .collect();

        // 6. 시간축 스무딩 (최근 N 프레임 평균)
        if self.smoothing {
            self.history.push_back(processed);
            if self.history.len() > SMOOTHING_FRAMES {
                self.history.pop_front();
            }
            self.averaged_colors()
        } else {
            processed
        }
    }

    /// 히스토리에서 프레임 평균 계산 (SyncLight: A 함수)
    fn averaged_colors(&self) -> Vec<(u8, u8, u8)> {
        let frame_count = self.history.len();
        if frame_count == 0 {
            return vec![(0, 0, 0); self.lamp_count as usize];
        }
        if frame_count == 1 {
            return self.history[0].clone();
        }

        let led_count = self.history[0].len();
        (0..led_count)
            .map(|i| {
                let mut r_sum = 0u32;
                let mut g_sum = 0u32;
                let mut b_sum = 0u32;
                for frame in &self.history {
                    if i < frame.len() {
                        r_sum += frame[i].0 as u32;
                        g_sum += frame[i].1 as u32;
                        b_sum += frame[i].2 as u32;
                    }
                }
                (
                    (r_sum / frame_count as u32) as u8,
                    (g_sum / frame_count as u32) as u8,
                    (b_sum / frame_count as u32) as u8,
                )
            })
            .collect()
    }
}

