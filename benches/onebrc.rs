use criterion::{Criterion, criterion_group, criterion_main};
use onebrc::parse_map_reduce_file;
use onebrc::parse_simple_file;
use std::hint::black_box;

const FILE_PATH: &str = "data/measurements-10.txt";

fn bench_parse_file(c: &mut Criterion) {
    c.bench_function("simple", |b| {
        b.iter(|| parse_simple_file(black_box(FILE_PATH), false))
    });

    c.bench_function("map-reduce-a", |b| {
        b.iter(|| parse_map_reduce_file(black_box(FILE_PATH), onebrc::MapReduceVariant::A, false))
    });

    c.bench_function("map-reduce-b", |b| {
        b.iter(|| parse_map_reduce_file(black_box(FILE_PATH), onebrc::MapReduceVariant::B, false))
    });
}

criterion_group!(benches, bench_parse_file);

criterion_main!(benches);
