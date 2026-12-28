use std::{hint::black_box, time::Duration};

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use data_format_comp::{av::*, pq::*, *};
//use tempfile::tempfile;

fn parquet(c: &mut Criterion) {
	let row_sizes: [usize; 16] = std::array::from_fn(|i| 50000 * (i + 1));
	let mut grp = c.benchmark_group("Parquet");

	// Benchmark time to write as a factor of row count.
	for size in row_sizes {
		grp.throughput(Throughput::ElementsAndBytes {
			elements: size as u64,
			bytes: size as u64 * 1016,
		});
		grp.sample_size(30);
		grp.measurement_time(Duration::from_secs(20));
		//grp.sampling_mode(criterion::SamplingMode::Flat);

		let data = std::sync::OnceLock::new();

		grp.bench_function(BenchmarkId::new("1 row group (1k string)", size), |b| {
			// First generate the input
			let dat = data.get_or_init(|| generate_random_rows(size, 1000..1001));

			b.iter_batched(
				|| {
					// Next open file to write to
					//let f = tempfile().unwrap();
					let f = std::io::sink();
					open_pq_file(f).unwrap()
				},
				|mut pf| {
					_ = pq::write_data(&mut pf, black_box(dat));
					close_pq_file(pf);
				},
				BatchSize::PerIteration,
			);
		});

		grp.bench_function(BenchmarkId::new("2 row groups (1k string)", size), |b| {
			// First generate the input
			let dat = data.get_or_init(|| generate_random_rows(size, 1000..1001));

			b.iter_batched(
				|| {
					// Next open file to write to
					//let f = tempfile().unwrap();
					let f = std::io::sink();
					open_pq_file(f).unwrap()
				},
				|mut pf| {
					let (h1, h2) = dat.split_at(dat.len() / 2);
					_ = pq::write_data(&mut pf, black_box(&h1));
					_ = pq::write_data(&mut pf, black_box(&h2));
					close_pq_file(pf);
				},
				BatchSize::PerIteration,
			);
		});
	}

	grp.finish();
}

fn avro(c: &mut Criterion) {
	let row_sizes: [usize; 16] = std::array::from_fn(|i| 50000 * (i + 1));
	let mut grp = c.benchmark_group("Avro");

	// Benchmark time to write as a factor of row count.
	for size in row_sizes {
		grp.throughput(Throughput::ElementsAndBytes {
			elements: size as u64,
			bytes: size as u64 * 1016,
		});
		grp.sample_size(30);
		grp.measurement_time(Duration::from_secs(20));
		//grp.sampling_mode(criterion::SamplingMode::Flat);

		grp.bench_function(BenchmarkId::new("1k string", size), |b| {
			// First generate the input
			let data = generate_random_rows(size, 1000..1001);

			b.iter_batched(
				|| {
					// Next open file to write to
					//let f = tempfile().unwrap();
					let f = std::io::sink();
					open_av_file(f).unwrap()
				},
				|mut pf| {
					av::write_data(&mut pf, black_box(&data)).unwrap();
					close_av_file(pf);
				},
				BatchSize::PerIteration,
			);
		});
	}

	grp.finish();
}

criterion_group!(comparisons, parquet, avro);
criterion_main!(comparisons);
