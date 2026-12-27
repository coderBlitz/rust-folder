use crate::MyMessage;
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
	let fields = vec![time_field, name_field, id_field];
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

impl From<MyMessage> for Value {
	fn from(row: MyMessage) -> Self {
		Value::Record(vec![
			(
				"receive_time".into(),
				Value::TimestampNanos(row.receive_time),
			),
			("name".into(), Value::String(row.name)),
			("id".into(), Value::Long(row.id)),
		])
	}
}

pub fn open_av_file<W: Write>(writer: W) -> apache_avro::AvroResult<AvFile<W>> {
	Writer::new(&SCHEMA, writer)
}
pub fn close_av_file<W: Write>(mut af: AvFile<W>) {
	_ = af.flush();
}

pub fn write_data<W: Write>(af: &mut AvFile<W>, data: &[MyMessage]) -> apache_avro::AvroResult<()> {
	/*let mut val = Value::Record(vec![
		("receive_time".into(), Value::TimestampNanos(0)),
		("name".into(), Value::String("".into())),
		("id".into(), Value::Long(0)),
	]);*/

	for row in data {
		// Extract inner vec of record to update and reuse the strings.
		// let Value::Record(ref mut inner) = val else {
		// 	continue;
		// };

		// Update field values
		// inner[0].1 = Value::TimestampNanos(row.receive_time);
		// inner[1].1 = Value::String(row.name.clone());
		// inner[2].1 = Value::Long(row.id);

		//af.append_value_ref(&val)?;
		af.append_ser(row).unwrap();
	}

	Ok(())
}
