import importlib.util
import json
from pathlib import Path
import unittest


root = Path(__file__).resolve().parents[1]
script = root / "scripts" / "update_api_catalog.py"
spec = importlib.util.spec_from_file_location("update_api_catalog", script)
catalog = importlib.util.module_from_spec(spec)
spec.loader.exec_module(catalog)


class SchemaConversionTest(unittest.TestCase):
    def test_property_names_and_instance_values_are_not_schema_keywords(self):
        source = {"type": "object", "properties": {
            "example": {"type": "string"},
            "nullable": {"type": "boolean"},
            "type": {"enum": ["x", "y"]},
        }, "default": {"nullable": True, "type": "user-data"}}
        self.assertEqual(catalog.schema(source), source)

    def test_nullable_and_exclusive_bounds_retain_their_meaning(self):
        self.assertEqual(catalog.schema({"type": "number", "nullable": True,
                                        "minimum": 1, "exclusiveMinimum": True}),
                         {"type": ["number", "null"], "exclusiveMinimum": 1})
        self.assertEqual(catalog.schema({"type": "integer", "maximum": 2,
                                        "exclusiveMaximum": False}),
                         {"type": "integer", "maximum": 2})

    def test_nullable_enums_include_null_without_changing_source_values(self):
        for kind, values in [("string", ["active", "stable"]), ("integer", [1, 2]),
                             ("string", [None, "pdf"])]:
            original = list(values)
            source = {"type": kind, "nullable": True, "enum": values}
            converted = catalog.schema(source)
            self.assertEqual(converted["enum"], original if None in original else [*original, None])
            self.assertEqual(source["enum"], original)
            self.assertEqual(converted["enum"].count(None), 1)

    def test_references_are_rewritten_only_in_schema_locations(self):
        source = {"properties": {"ref": {"$ref": "#/components/schemas/Item"}},
                  "default": {"$ref": "application-value"}}
        converted = catalog.schema(source)
        self.assertEqual(converted["properties"]["ref"]["$ref"], "#/definitions/Item")
        self.assertEqual(converted["default"], source["default"])
        self.assertEqual(list(catalog.references(converted)), ["Item"])

    def test_nullable_compositions_keep_non_null_constraints_and_annotations(self):
        for keyword in ["allOf", "anyOf", "oneOf", "not"]:
            constraint = {"type": "object", "required": ["id"]}
            source = {"type": "object", "nullable": True, "readOnly": True,
                      keyword: constraint if keyword == "not" else [constraint]}
            converted = catalog.schema(source)
            self.assertTrue(converted["readOnly"])
            self.assertEqual(converted["anyOf"], [
                {key: value for key, value in source.items() if key not in ["nullable", "readOnly"]},
                {"type": "null"},
            ])

    def test_nullable_references_keep_annotations_at_the_property_root(self):
        source = {"$ref": "#/components/schemas/Item", "nullable": True,
                  "description": "An optional item", "readOnly": True,
                  "writeOnly": False,
                  "default": {"nullable": True, "$ref": "instance-value"}}
        converted = catalog.schema(source)
        self.assertEqual(converted["anyOf"], [{"$ref": "#/definitions/Item"},
                                              {"type": "null"}])
        for key in ("description", "readOnly", "writeOnly", "default"):
            self.assertEqual(converted[key], source[key])
        self.assertEqual(list(catalog.references(converted)), ["Item"])

    def test_nullable_reference_constraints_do_not_overwrite_sibling_compositions(self):
        instance = {"nullable": True, "$ref": "instance-value"}
        source = {"$ref": "#/components/schemas/Item", "nullable": True,
                  "anyOf": [{"enum": [instance]}, {"type": "number", "minimum": 1,
                                                  "exclusiveMinimum": True}]}
        converted = catalog.schema(source)
        non_null, null = converted["anyOf"]
        self.assertEqual(null, {"type": "null"})
        reference, constraints = non_null["allOf"]
        self.assertEqual(reference, {"$ref": "#/definitions/Item"})
        self.assertEqual(constraints["anyOf"], [{"enum": [instance]},
                                                {"type": "number", "exclusiveMinimum": 1}])

    def test_reference_resolution_cannot_fetch_external_resources(self):
        with self.assertRaises(ValueError):
            catalog.resolve({}, {"$ref": "https://example.test/schema"})


class PolicyTest(unittest.TestCase):
    def test_bundled_operations_carry_the_reviewed_decisions(self):
        decisions = json.loads((root / "api" / "policy.json").read_text())
        operations = json.loads((root / "api" / "catalog.json").read_text())
        catalog.validate_policy(decisions)
        self.assertEqual(set(operations), set(decisions))
        for key, decision in decisions.items():
            operation = operations[key]
            self.assertEqual((operation["method"].lower(), operation["path"], operation["access"]),
                             (decision["method"], decision["path"], decision["access"]), key)
            if decision["access"] == "query":
                self.assertEqual(operation["retry"], decision.get("retry", "read"), key)

    def test_query_approvals_need_a_read_method_and_a_retry_decision_for_submissions(self):
        for decision in [
            {"method": "delete", "access": "query", "retry": "never"},
            {"method": "post", "access": "query"},
        ]:
            with self.assertRaises(ValueError):
                catalog.validate_policy({"v2.Example": decision})
        catalog.validate_policy({
            "v2.Excluded": {"method": "delete", "access": "not-query"},
            "v2.Search": {"method": "post", "access": "query", "retry": "read"},
            "v2.Get": {"method": "get", "access": "query"},
        })


if __name__ == "__main__":
    unittest.main()
