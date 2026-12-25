use std::process::Command;

#[test]
fn discovery_and_invalid_inputs_do_not_load_credentials_or_site_configuration() {
    let binary = env!("CARGO_BIN_EXE_datadog-cli");
    let output = Command::new(binary)
        .args([
            "--site",
            "invalid-site",
            "--auth-method",
            "oauth",
            "--pup-org",
            "nonexistent",
            "capabilities",
            "list",
            "--domain",
            "ci-visibility-pipelines",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        data["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == "v2.SearchCIAppPipelineEvents")
    );
    let output = Command::new(binary)
        .args([
            "--site",
            "invalid-site",
            "--auth-method",
            "oauth",
            "--pup-org",
            "nonexistent",
            "--error-format",
            "json",
            "query",
            "v2.ListTeams",
            "--input",
            r#"{"query":{"page[size]":"sensitive-value"}}"#,
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let diagnostic: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(diagnostic["error"]["kind"], "invalid_input");
    let message = diagnostic["error"]["message"].as_str().unwrap();
    assert!(
        message.contains(
            "violates the API schema: /query/page[size]: value is not of type \"integer\""
        )
    );
    assert!(!message.contains("sensitive-value"));
}

#[test]
fn mcp_discovery_is_offline_and_unreviewed_tools_are_rejected_before_authentication() {
    let binary = env!("CARGO_BIN_EXE_datadog-cli");
    let output = Command::new(binary)
        .args([
            "--site",
            "invalid-site",
            "--auth-method",
            "oauth",
            "--pup-org",
            "nonexistent",
            "mcp",
            "list",
            "--toolset",
            "dbm",
            "--limit",
            "1",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let list: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(list["data"].as_array().unwrap().len(), 1);
    let output = Command::new(binary)
        .args(["mcp", "list", "--toolset", "unknown"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("reviewed toolsets: "));
    assert!(String::from_utf8_lossy(&output.stderr).contains(", dbm, "));
    let output = Command::new(binary)
        .args([
            "--site",
            "invalid-site",
            "--auth-method",
            "oauth",
            "--pup-org",
            "nonexistent",
            "--error-format",
            "json",
            "mcp",
            "call",
            "execute_code",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("not a reviewed read or analysis tool")
    );
    let output = Command::new(binary)
        .args([
            "--site",
            "ddog-gov.com",
            "--auth-method",
            "oauth",
            "--pup-org",
            "nonexistent",
            "--error-format",
            "json",
            "mcp",
            "show",
            "find_datadog_database_instances",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("not supported on this site"));
}

#[test]
fn mistyped_names_and_empty_searches_say_where_to_look() {
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_datadog-cli"))
            .args(args)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8(output.stderr).unwrap(),
        )
    };
    for (args, suggestion) in [
        (
            &["query", "v2.GetRumConfig"][..],
            "closest: v2.GetRUMConfig",
        ),
        (
            &["capabilities", "list", "--domain", "oncall"],
            "closest: on-call",
        ),
        (
            &["mcp", "show", "get_datadog_monitor_templates"],
            "closest: get_monitor_templates",
        ),
    ] {
        let (code, stderr) = run(args);
        assert_eq!(code, Some(1));
        assert!(stderr.contains(suggestion), "{stderr}");
    }
    for (command, other) in [("capabilities", "mcp"), ("mcp", "capabilities")] {
        let (code, stderr) = run(&[command, "list", "--search", "nonexistent-product"]);
        assert_eq!(code, Some(0));
        assert!(
            stderr.contains(&format!("{other} list --search")),
            "{stderr}"
        );
    }
    let (_, stderr) = run(&["capabilities", "list", "--search", "monitors"]);
    assert!(stderr.is_empty(), "{stderr}");
}

#[test]
fn config_commands_reject_output_formats_they_cannot_produce() {
    let output = Command::new(env!("CARGO_BIN_EXE_datadog-cli"))
        .args(["config", "show", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Config commands print text"));
}
