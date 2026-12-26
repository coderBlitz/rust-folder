use rand::{
	Rng,
	distr::{Alphabetic, Distribution, SampleString, StandardUniform, Uniform},
};

pub mod av;
pub mod pq;

pub struct RowData(i64, String, i64);
impl Distribution<RowData> for StandardUniform {
	fn sample<R: rand::prelude::Rng + ?Sized>(&self, rng: &mut R) -> RowData {
		// Sample random string size then create row data with all random data.
		let str_len: usize = Uniform::new(16, 32).unwrap().sample(rng);
		RowData(
			self.sample(rng),
			self.sample_string(rng, str_len),
			self.sample(rng),
		)
	}
}
pub fn generate_random_rows(n: usize, str_len: std::ops::Range<usize>) -> Vec<RowData> {
	let mut rng = rand::rng();
	let len_dist: Uniform<usize> = str_len.try_into().unwrap();
	let mut len_iter = len_dist.sample_iter(rand::rng());

	// Generate the rows
	(0..n)
		.map(|_| {
			RowData(
				rng.next_u64() as i64,
				Alphabetic.sample_string(&mut rng, len_iter.next().unwrap()),
				rng.next_u64() as i64,
			)
		})
		.collect()
}
