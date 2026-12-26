use crate::RowData;
use std::{collections::BTreeMap, io::Write, sync::LazyLock};

use apache_avro::{schema::*, types::Value, writer::Writer};

fn create_schema() -> Schema {
	// First field definition.
	let time_field = RecordField {
		name: "receive_time".into(),
		doc: None,
		aliases: Vec::new(),
		default: None,
		schema: Schema::TimestampNanos,
		custom_attributes: BTreeMap::new(),
	};
	// Second field definition.
	let name_field = RecordField {
		name: "name".into(),
		doc: None,
		aliases: Vec::new(),
		default: None,
		schema: Schema::String,
		custom_attributes: BTreeMap::new(),
	};
	// Third fied definition.
	let id_field = RecordField {
		name: "id".into(),
		doc: None,
		aliases: Vec::new(),
		default: None,
		schema: Schema::Long,
		custom_attributes: BTreeMap::new(),
	};

	// Collect all fields and create the lookup.
	let fields = vec![time_field, name_field];
	let lookup = [
		("receive_time".into(), 0),
		("name".into(), 1),
		("id".into(), 2),
	]
	.into();

	// Create the schema
	Schema::Record(RecordSchema {
		name: Name::new("my_message").unwrap(),
		aliases: None,
		doc: None,
		fields,
		lookup,
		attributes: BTreeMap::new(),
	})
}

type AvFile<W> = Writer<'static, W>;

static SCHEMA: LazyLock<Schema> = LazyLock::new(create_schema);

impl From<RowData> for Value {
	fn from(row: RowData) -> Self {
		Value::Record(vec![
			("receive_time".into(), Value::TimestampNanos(row.0)),
			("name".into(), Value::String(row.1)),
			("id".into(), Value::Long(row.2)),
		])
	}
}

pub fn open_pq_file<W: Write>(writer: W) -> apache_avro::AvroResult<AvFile<W>> {
	Writer::new(&SCHEMA, writer)
}
pub fn close_pq_file<W: Write>(mut af: AvFile<W>) {
	_ = af.flush();
}
