use criterion::{Criterion, criterion_group, criterion_main};
use onebrc::parse_map_reduce_file;
use onebrc::parse_simple_file;
use std::hint::black_box;

fn parse_file(c: &mut Criterion, line_count: i32, large_file: bool) {
    let file_path: &str = &format!("data/measurements-{}.txt", line_count);
    let mut group = c.benchmark_group(format!("parse_file_{}", line_count));

    if large_file {
        group
            .sample_size(10)
            .measurement_time(std::time::Duration::from_secs(1000));
    }

    group.bench_function("simple", |b| {
        b.iter(|| parse_simple_file(black_box(file_path), false))
    });

    group.bench_function("map-reduce-a", |b| {
        b.iter(|| parse_map_reduce_file(black_box(file_path), onebrc::MapReduceVariant::A, false))
    });

    group.bench_function("map-reduce-b", |b| {
        b.iter(|| parse_map_reduce_file(black_box(file_path), onebrc::MapReduceVariant::B, false))
    });
}

fn bench_parse_file_10(c: &mut Criterion) {
    parse_file(c, 10, false);
}

fn bench_parse_file_100000(c: &mut Criterion) {
    parse_file(c, 100000, false);
}

fn bench_parse_file_1000000000(c: &mut Criterion) {
    parse_file(c, 1000000000, true);
}

criterion_group!(
    benches,
    bench_parse_file_10,
    bench_parse_file_100000,
    bench_parse_file_1000000000
);

criterion_main!(benches);
