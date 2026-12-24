// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use crate::condition::tests::{eq, woven};
use crate::Condition;

#[test]
fn each_written_case_holds_where_it_says() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("holds.json")).unwrap();
    for case in cases {
        let when: Condition = serde_json::from_value(case["when"].clone()).unwrap();
        let at: BTreeMap<String, i32> = serde_json::from_value(case["state"].clone()).unwrap();
        let holds = case["holds"].as_bool().unwrap();
        assert_eq!((when.holds(&at), when.clone().holds(&at), when.holds(&at)), (holds, holds, holds), "{}", case["about"]);
    }
}

#[test]
fn a_condition_made_from_a_meaning_is_sent_a_range_a_term_and_one_made_from_clauses_as_made() {
    let sent = serde_json::to_value(Condition::of(&woven(""))).unwrap();
    let term = |variable: &str, compare: &str, value: i32| serde_json::json!({ "variable": variable, "compare": compare, "value": value });
    let ranged = [term("finish", "Ge", 1), term("finish", "Lt", 9), term("hat", "Eq", 3), term("weave", "Ge", 0), term("weave", "Lt", 5)];
    assert_eq!(sent["clauses"], serde_json::json!([ranged]));
    assert_eq!(serde_json::from_value::<Condition>(sent).unwrap().meaning(), &woven(""));
    let renamed = Condition::of(&woven("")).renamed(|name| format!("ns.{name}"));
    assert_eq!(serde_json::to_value(&renamed).unwrap()["clauses"].as_array().unwrap().len(), 1, "renamed, it is no spelling of its values");
    let either = serde_json::to_value(eq("hat", 1).or(&eq("hat", 2))).unwrap();
    assert_eq!(either["clauses"], serde_json::json!([[term("hat", "Eq", 1)], [term("hat", "Eq", 2)]]));
}
