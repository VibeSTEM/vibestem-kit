//! 测量 `.pa` DSL 解析与格式化的 CPU 基线。

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vibestem_dsl_core::{format_source, parse};

const SOURCE: &str = include_str!("../tests/fixtures/artifacts.pa");

fn benchmark_dsl_core(criterion: &mut Criterion) {
    let parsed = match parse(SOURCE) {
        Ok(document) => document,
        Err(error) => panic!("benchmark fixture must parse: {error}"),
    };

    criterion.bench_function("dsl/parse_artifacts_fixture", |bencher| {
        bencher.iter(|| parse(black_box(SOURCE)))
    });
    criterion.bench_function("dsl/format_source_artifacts_fixture", |bencher| {
        bencher.iter(|| format_source(black_box(SOURCE)))
    });
    criterion.bench_function("dsl/format_parsed_artifacts_document", |bencher| {
        bencher.iter(|| vibestem_dsl_core::format_document(black_box(&parsed)))
    });
}

criterion_group!(benches, benchmark_dsl_core);
criterion_main!(benches);
