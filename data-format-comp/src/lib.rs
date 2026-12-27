use rand::{
	Rng,
	distr::{Alphabetic, Distribution, SampleString, StandardUniform, Uniform},
};
use serde::{Deserialize, Serialize};

pub mod av;
pub mod pq;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename = "my_message")]
pub struct MyMessage {
	receive_time: i64,
	name: String,
	id: i64,
}
impl Distribution<MyMessage> for StandardUniform {
	fn sample<R: rand::prelude::Rng + ?Sized>(&self, rng: &mut R) -> MyMessage {
		// Sample random string size then create row data with all random data.
		let str_len: usize = Uniform::new(16, 32).unwrap().sample(rng);
		MyMessage {
			receive_time: self.sample(rng),
			name: self.sample_string(rng, str_len),
			id: self.sample(rng),
		}
	}
}
pub fn generate_random_rows(n: usize, str_len: std::ops::Range<usize>) -> Vec<MyMessage> {
	let mut rng = rand::rng();
	let len_dist: Uniform<usize> = str_len.try_into().unwrap();
	let mut len_iter = len_dist.sample_iter(rand::rng());

	// Generate the rows
	(0..n)
		.map(|_| MyMessage {
			receive_time: rng.next_u64() as i64,
			name: Alphabetic.sample_string(&mut rng, len_iter.next().unwrap()),
			id: rng.next_u64() as i64,
		})
		.collect()
}
