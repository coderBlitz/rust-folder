use crate::MyMessage;
use parquet::{
	data_type,
	file::{properties::WriterProperties, writer::SerializedFileWriter},
	schema::parser,
};
use std::{io::Write, sync::Arc};

const SCHEMA: &str = "
message my_message {
    required int64 receive_time (TIMESTAMP(NANOS, false));
    required byte_array name (string);
    required int64 id;
}
";

type PqFile<W> = SerializedFileWriter<W>;

pub fn open_pq_file<W: Write + Send>(writer: W) -> parquet::errors::Result<PqFile<W>> {
	let my_schema_type =
		Arc::new(parser::parse_message_type(SCHEMA).expect("Failed to parse schema"));
	let props = Arc::new(WriterProperties::new());

	SerializedFileWriter::new(writer, my_schema_type, props)
}
pub fn close_pq_file<W: Write + Send>(pf: PqFile<W>) {
	_ = pf.close();
}

/// Write the given slice of data as a single row group, returning number of
/// rows written.
pub fn write_data<W: Write + Send>(
	pf: &mut PqFile<W>,
	data: &[MyMessage],
) -> parquet::errors::Result<i64> {
	let mut row = pf.next_row_group()?;

	let mut time_data = Vec::with_capacity(data.len());
	let mut name_data = Vec::with_capacity(data.len());
	let mut id_data = Vec::with_capacity(data.len());
	for row in data {
		time_data.push(row.receive_time);
		name_data.push(row.name.as_bytes().into());
		id_data.push(row.id);
	}

	// Write timestamp
	if let Ok(Some(mut times)) = row.next_column() {
		let writer = times.typed::<data_type::Int64Type>();
		writer
			.write_batch(&time_data[..], None, None)
			.expect("Timestamp write failed");

		times.close().expect("Times close failed");
	}

	// Write names
	if let Ok(Some(mut names)) = row.next_column() {
		let writer = names.typed::<data_type::ByteArrayType>();
		writer
			.write_batch(&name_data[..], None, None)
			.expect("Names write failed");

		names.close().expect("Names close failed");
	}

	// Write ids
	if let Ok(Some(mut ids)) = row.next_column() {
		let writer = ids.typed::<data_type::Int64Type>();
		writer
			.write_batch(&id_data[..], None, None)
			.expect("IDs write failed");

		ids.close().expect("IDs close failed");
	}

	let meta = row.close()?;

	Ok(meta.num_rows())
}
