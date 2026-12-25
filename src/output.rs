use comfy_table::{Table, presets::UTF8_FULL};
use serde_json::Value;
use std::io::{self, IsTerminal, Write};

pub enum Format {
    Json,
    JsonLines,
    Table,
}

impl Format {
    pub fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "json" => Ok(Format::Json),
            "jsonl" => Ok(Format::JsonLines),
            "table" => Ok(Format::Table),
            _ => Err(format!("Invalid format: {}", s)),
        }
    }
}

pub fn print_api_diagnostics(data: &Value) -> io::Result<()> {
    let stderr = io::stderr();
    write_api_diagnostics(data, &mut stderr.lock())
}

fn write_api_diagnostics(data: &Value, writer: &mut impl Write) -> io::Result<()> {
    let meta = &data["meta"]["api"];
    if let Some(pages) = meta["pages"].as_array() {
        for page in pages {
            write_api_diagnostics(&serde_json::json!({"meta":{"api":page}}), writer)?;
        }
    }
    if meta["status"].as_str() == Some("timeout") {
        crate::diagnostics::write(
            writer,
            format_args!("Warning: Datadog response timed out; results may be incomplete"),
        )?;
    }
    if let Some(warnings) = meta["warnings"].as_array() {
        for warning in warnings {
            crate::diagnostics::write(
                writer,
                format_args!("Warning: Datadog returned a response warning: {warning}"),
            )?;
        }
    }
    if let Some(violations) = data["meta"]["result"]["schema_violations"]
        .as_array()
        .filter(|violations| !violations.is_empty())
    {
        let violations = violations
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("; ");
        crate::diagnostics::write(
            writer,
            format_args!(
                "Warning: the response deviates from the bundled API schema: {violations}"
            ),
        )?;
    }
    Ok(())
}

/// Points a search that found nothing elsewhere, because an empty list alone
/// reads as an unsupported product.
pub fn print_empty_search(data: &Value, elsewhere: &str) -> io::Result<()> {
    if data["pagination"]["total_count"] == 0 {
        crate::diagnostics::write(
            &mut io::stderr().lock(),
            format_args!(
                "Nothing contains every word; try fewer or singular words, or {elsewhere}"
            ),
        )?;
    }
    Ok(())
}

pub fn print(data: &Value, format: &Format) -> io::Result<()> {
    let stdout = io::stdout();
    let mut writer = io::BufWriter::new(stdout.lock());
    write(data, format, &mut writer, stdout.is_terminal())?;
    writer.flush()
}

pub fn print_scalar(data: &Value, format: &Format) -> io::Result<()> {
    if !matches!(format, Format::Table) {
        return print(data, format);
    }
    let stdout = io::stdout();
    let mut writer = io::BufWriter::new(stdout.lock());
    write_scalar_table(data, &mut writer)?;
    writer.flush()
}

fn write_scalar_table(data: &Value, writer: &mut impl Write) -> io::Result<()> {
    let columns = data["data"]["columns"].as_array().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Scalar output requires columns",
        )
    })?;
    let rows = columns
        .first()
        .and_then(|column| column["values"].as_array())
        .map_or(0, Vec::len);
    if rows == 0 {
        return writeln!(writer, "No data");
    }
    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(columns.iter().enumerate().map(|(index, column)| {
        format!(
            "[{index}] {} ({})",
            column["name"].as_str().unwrap_or("unnamed"),
            column["type"].as_str().unwrap_or("unknown")
        )
    }));
    for row in 0..rows {
        table.add_row(columns.iter().map(|column| {
            let value = &column["values"][row];
            if value.is_null() {
                "-".into()
            } else {
                value.to_string()
            }
        }));
    }
    writeln!(writer, "{table}")
}

pub fn write(
    data: &Value,
    format: &Format,
    writer: &mut impl Write,
    pretty: bool,
) -> io::Result<()> {
    match format {
        Format::Json => {
            if pretty {
                serde_json::to_writer_pretty(&mut *writer, data)?;
            } else {
                serde_json::to_writer(&mut *writer, data)?;
            }
            writeln!(writer)
        }
        Format::JsonLines => {
            let data = data.get("data").unwrap_or(data);
            if let Some(items) = data.as_array() {
                for item in items {
                    serde_json::to_writer(&mut *writer, item)?;
                    writeln!(writer)?;
                }
            } else {
                serde_json::to_writer(&mut *writer, data)?;
                writeln!(writer)?;
            }
            Ok(())
        }
        Format::Table => write_table(data, writer),
    }
}

fn write_table(data: &Value, writer: &mut impl Write) -> io::Result<()> {
    let data = data.get("data").unwrap_or(data);
    let items: Vec<&Value> = match data {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![data],
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Table output requires an object or an array of objects",
            ));
        }
    };
    if items.is_empty() {
        return writeln!(writer, "No data");
    }
    if items.iter().any(|item| !item.is_object()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Table rows must be objects",
        ));
    }

    let headers: std::collections::BTreeSet<&String> = items
        .iter()
        .filter_map(|item| item.as_object())
        .flat_map(|item| item.keys())
        .collect();
    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(&headers);
    for item in items {
        table.add_row(
            headers
                .iter()
                .map(|key| format_value(item.get(*key)))
                .collect::<Vec<_>>(),
        );
    }
    writeln!(writer, "{table}")
}

fn format_value(value: Option<&Value>) -> String {
    match value {
        None => "-".to_string(),
        Some(Value::Null) => "-".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(arr)) => {
            if arr.is_empty() {
                "[]".to_string()
            } else {
                format!("[{} items]", arr.len())
            }
        }
        Some(Value::Object(_)) => "{...}".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn api_diagnostics_are_explicit_and_independent_of_the_record_format() {
        let data = json!({
            "data": [{"message":"timeout", "warnings":["record warning"]}],
            "meta": {"api": {"status":"timeout", "warnings":[{"code":"partial", "detail":"line one\nline two"}]}}
        });
        for format in [Format::Json, Format::JsonLines, Format::Table] {
            let mut diagnostics = Vec::new();
            write_api_diagnostics(&data, &mut diagnostics).unwrap();
            let diagnostics = String::from_utf8(diagnostics).unwrap();
            assert_eq!(diagnostics.lines().count(), 2);
            assert!(diagnostics.contains("results may be incomplete"));
            assert!(diagnostics.contains("partial"));
            let mut output = Vec::new();
            write(&data, &format, &mut output, false).unwrap();
            let output = String::from_utf8(output).unwrap();
            assert!(!output.contains("Warning:"));
            if matches!(format, Format::JsonLines) {
                assert_eq!(
                    serde_json::from_str::<Value>(&output).unwrap(),
                    data["data"][0]
                );
            }
        }
        for meta in [
            json!({}),
            json!({"status":"done", "warnings":[]}),
            json!({"status":"future-status"}),
        ] {
            let mut diagnostics = Vec::new();
            write_api_diagnostics(
                &json!({"data":[{"status":"timeout", "warnings":["custom"]}], "meta":{"api":meta}}),
                &mut diagnostics,
            )
            .unwrap();
            assert!(diagnostics.is_empty());
        }
        for meta in [
            json!({"warnings":[{"code":"partial"}]}),
            json!({"status":"timeout"}),
        ] {
            let mut diagnostics = Vec::new();
            write_api_diagnostics(&json!({"meta":{"api":meta}}), &mut diagnostics).unwrap();
            assert_eq!(String::from_utf8(diagnostics).unwrap().lines().count(), 1);
        }
        for (violations, expected) in [
            (json!([]), ""),
            (
                json!(["/0/id: null is not of type \"string\"", "2 more"]),
                "Warning: the response deviates from the bundled API schema: \
                 /0/id: null is not of type \"string\"; 2 more\n",
            ),
        ] {
            let mut diagnostics = Vec::new();
            write_api_diagnostics(
                &json!({"meta":{"result":{"schema_violations":violations}}}),
                &mut diagnostics,
            )
            .unwrap();
            assert_eq!(String::from_utf8(diagnostics).unwrap(), expected);
        }
    }

    #[test]
    fn closed_diagnostic_pipes_do_not_discard_results() {
        struct Failed(io::ErrorKind);
        impl Write for Failed {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(self.0.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let data = json!({"data":[{"id":1}], "meta":{"api":{"status":"timeout"}}});
        write_api_diagnostics(&data, &mut Failed(io::ErrorKind::BrokenPipe)).unwrap();
        let mut output = Vec::new();
        write(&data, &Format::JsonLines, &mut output, false).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&output).unwrap(),
            json!({"id":1})
        );
        assert_eq!(
            write_api_diagnostics(&data, &mut Failed(io::ErrorKind::PermissionDenied))
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
    }

    #[test]
    fn jsonlines_preserves_records_without_metadata() {
        let mut output = Vec::new();
        write(
            &json!({"data": [{"id": 1}, {"id": 2}], "pagination": {"next_cursor": "next"}}),
            &Format::JsonLines,
            &mut output,
            false,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "{\"id\":1}\n{\"id\":2}\n"
        );
    }

    #[test]
    fn table_supports_details_and_sparse_rows() {
        for data in [
            json!({"data": {"id": 1}}),
            json!({"data": [{"a": 1}, {"b": 2}]}),
        ] {
            let mut output = Vec::new();
            write(&data, &Format::Table, &mut output, false).unwrap();
            assert!(!output.is_empty());
        }
        assert!(write(&json!([1]), &Format::Table, &mut Vec::new(), false).is_err());
    }

    #[test]
    fn every_format_propagates_broken_pipe() {
        struct Closed;
        impl Write for Closed {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        for format in [Format::Json, Format::JsonLines, Format::Table] {
            let error =
                write(&json!({"data": [{"id": 1}]}), &format, &mut Closed, false).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        }
    }

    #[test]
    fn scalar_formats_preserve_duplicate_columns_and_values() {
        let data = json!({"data": {"columns": [
            {"name": "a", "type": "group", "values": [["prod"]]},
            {"name": "a", "type": "number", "values": [1.25]},
            {"type": "number", "values": [null]}
        ]}});
        let mut table = Vec::new();
        write_scalar_table(&data, &mut table).unwrap();
        let table = String::from_utf8(table).unwrap();
        for text in [
            "[0] a (group)",
            "[1] a (number)",
            "[2] unnamed (number)",
            "prod",
            "1.25",
        ] {
            assert!(table.contains(text));
        }
        let mut jsonl = Vec::new();
        write(&data, &Format::JsonLines, &mut jsonl, false).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&jsonl).unwrap(),
            data["data"]
        );
        assert_eq!(jsonl.iter().filter(|&&byte| byte == b'\n').count(), 1);
    }

    #[test]
    fn jsonlines_details_omit_the_envelope() {
        let mut output = Vec::new();
        write(
            &json!({"data": {"id": 1}, "meta": {"query": "q"}}),
            &Format::JsonLines,
            &mut output,
            false,
        )
        .unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "{\"id\":1}\n");
    }
}
