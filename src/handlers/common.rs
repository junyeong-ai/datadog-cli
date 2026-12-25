use crate::error::{DatadogError, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;

pub const DEFAULT_STACK_TRACE_LINES: usize = 10;

pub(crate) fn api_count(value: Option<&Value>) -> Result<Option<usize>> {
    value
        .filter(|value| !value.is_null())
        .map(|value| {
            usize::deserialize(value).map_err(|error| DatadogError::DecodeError(error.to_string()))
        })
        .transpose()
}

/// Formats a time the API reports in Unix seconds as `--from` and `--to` accept it.
pub(crate) fn api_time(seconds: i64) -> Result<String> {
    crate::time::rfc3339(seconds)
        .map_err(|_| DatadogError::DecodeError("API returned an unrepresentable time".into()))
}

pub trait TagFilter {
    /// The effective filter: explicit argument, then the config default
    /// carried by the client, then `"*"` (keep everything).
    fn resolve_tag_filter<'a>(
        &self,
        arg: Option<&'a str>,
        client: &'a crate::datadog::DatadogClient,
    ) -> &'a str {
        arg.or_else(|| client.get_tag_filter()).unwrap_or("*")
    }

    fn filter_tags(&self, tags: &[String], filter: &str) -> Vec<String> {
        match filter {
            "*" => tags.to_vec(),
            "" => Vec::new(),
            filter => {
                let prefixes: Vec<&str> = filter
                    .split(',')
                    .map(str::trim)
                    .filter(|prefix| !prefix.is_empty())
                    .collect();
                tags.iter()
                    .filter(|tag| prefixes.iter().any(|p| tag.starts_with(p)))
                    .cloned()
                    .collect()
            }
        }
    }

    fn filter_tags_map(
        &self,
        tags_map: Option<&HashMap<String, Vec<String>>>,
        filter: &str,
    ) -> Option<HashMap<String, Vec<String>>> {
        match filter {
            "*" => tags_map.cloned(),
            "" => None,
            filter => tags_map.map(|map| {
                let prefixes: Vec<&str> = filter
                    .split(',')
                    .map(str::trim)
                    .filter(|prefix| !prefix.is_empty())
                    .collect();
                let mut filtered_map = HashMap::new();

                for (source, tags) in map.iter() {
                    let filtered_tags: Vec<String> = tags
                        .iter()
                        .filter(|tag| prefixes.iter().any(|p| tag.starts_with(p)))
                        .cloned()
                        .collect();

                    if !filtered_tags.is_empty() {
                        filtered_map.insert(source.clone(), filtered_tags);
                    }
                }

                filtered_map
            }),
        }
    }
}

pub trait ResponseFormatter {
    fn with_api_meta(&self, mut output: Value, meta: Option<Value>) -> Value {
        if let Some(meta) = meta.filter(|meta| !meta.is_null()) {
            output["meta"]["api"] = meta;
        }
        output
    }

    fn format_list(&self, data: Value, pagination: Option<Value>, meta: Option<Value>) -> Value {
        let mut response = json!({ "data": data });

        if let Some(p) = pagination {
            response["pagination"] = p;
        }

        if let Some(m) = meta {
            response["meta"] = m;
        }

        response
    }

    fn format_detail(&self, data: Value) -> Value {
        json!({ "data": data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestHandler;
    impl TagFilter for TestHandler {}
    #[test]
    fn tag_filters_keep_all_none_or_the_listed_prefixes() {
        let tags = ["env:prod".to_string(), "service:api".to_string()];
        assert_eq!(TestHandler.filter_tags(&tags, "*"), tags);
        assert_eq!(TestHandler.filter_tags(&tags, "env:,"), ["env:prod"]);
        assert!(TestHandler.filter_tags(&tags, "").is_empty());
        assert!(TestHandler.filter_tags(&tags, ", ,").is_empty());
    }
}
