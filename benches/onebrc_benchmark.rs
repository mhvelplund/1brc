use criterion::{Criterion, criterion_group, criterion_main};
use onebrc::{map_reduce_parse, simple_parse};
use std::hint::black_box;

fn criterion_benchmark(c: &mut Criterion) {
    // "fib 20" is the name of the test in the report
    c.bench_function("simple measurements-100000", |b| {
        // b.iter runs the logic repeatedly
        // black_box prevents the compiler from optimizing away the result
        b.iter(|| {
            simple_parse(black_box(
                "/home/mhvelplund/projects/onebrc/data/measurements-100000.txt",
            ))
        })
    });

    c.bench_function("map-reduce measurements-100000", |b| {
        // b.iter runs the logic repeatedly
        // black_box prevents the compiler from optimizing away the result
        b.iter(|| {
            map_reduce_parse(black_box(
                "/home/mhvelplund/projects/onebrc/data/measurements-100000.txt",
            ))
        })
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
