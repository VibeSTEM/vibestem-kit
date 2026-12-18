//! 零依赖网格布局微基准；使用 `cargo run --release -p vibestem-grid-layout --example grid_layout_bench` 运行。

use std::hint::black_box;
use std::time::Instant;

use vibestem_grid_layout::{
    CellMetrics, GridRow, GridSpec, HorizontalAlignment, RowSpacing, layout_grid,
};

fn build_fixture(
    rows: usize,
    cols: usize,
    spacing: Option<RowSpacing>,
) -> (Vec<GridRow>, GridSpec) {
    let grid_rows = (0..rows)
        .map(|row| {
            let cells = (0..cols)
                .map(|col| CellMetrics {
                    width: 24.0 + ((row * 7 + col * 13) % 40) as f64,
                    ascent: 10.0 + ((row + col) % 6) as f64,
                    descent: 3.0 + ((row * 3 + col) % 4) as f64,
                })
                .collect();
            GridRow::Cells(cells)
        })
        .collect();
    let spec = GridSpec {
        column_widths: vec![None; cols],
        column_alignments: (0..cols)
            .map(|col| match col % 3 {
                0 => HorizontalAlignment::Left,
                1 => HorizontalAlignment::Center,
                _ => HorizontalAlignment::Right,
            })
            .collect(),
        vertical_rules: (0..=cols).collect(),
        horizontal_rules: (0..=rows).collect(),
        column_gap: 6.0,
        row_gap: 4.0,
        minimum_row_ascent: 8.0,
        minimum_row_descent: 2.0,
        row_spacing: spacing,
        base_row_ascent: 11.0,
        base_row_descent: 3.0,
        base_row_leading: 2.0,
    };
    (grid_rows, spec)
}

fn measure(name: &str, iterations: u32, rows: &[GridRow], spec: &GridSpec) {
    for _ in 0..100 {
        let _ = black_box(layout_grid(black_box(rows), black_box(spec)));
    }
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = black_box(layout_grid(black_box(rows), black_box(spec)));
    }
    let elapsed = start.elapsed();
    let per_iter_ns = elapsed.as_secs_f64() * 1e9 / f64::from(iterations);
    println!("{name}: {per_iter_ns:.1} ns/iter ({iterations} iterations)");
}

fn main() {
    let (small_rows, small_spec) = build_fixture(4, 4, None);
    let (medium_rows, medium_spec) = build_fixture(
        30,
        8,
        Some(RowSpacing::ExpandToFit {
            base_height: 16.0,
            base_baseline: 12.0,
        }),
    );
    let (large_rows, large_spec) = build_fixture(200, 12, None);

    measure("grid/layout_4x4_rules", 500_000, &small_rows, &small_spec);
    measure(
        "grid/layout_30x8_expand_to_fit",
        100_000,
        &medium_rows,
        &medium_spec,
    );
    measure("grid/layout_200x12_rules", 20_000, &large_rows, &large_spec);
}
