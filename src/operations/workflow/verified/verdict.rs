use super::model::{Assessment, TestEvidence, VerificationChecks};
use blazingly_json::{Map, Value, json};

const WITNESSES: usize = 3;

pub(super) fn assess(
    phase: &str,
    files: &[String],
    checks: &VerificationChecks,
    tests: &TestEvidence,
) -> Assessment {
    let mut blockers = Vec::new();
    let mut blocker_evidence = Vec::new();
    let mut limitations = Vec::new();
    if phase == "plan" {
        limitations.push(
            "verification has not run; apply the edit and call verified_change with phase=verify"
                .to_owned(),
        );
    } else if !files.is_empty() {
        assess_repository_checks(
            checks,
            &mut blockers,
            &mut blocker_evidence,
            &mut limitations,
        );
        assess_tests(tests, &mut limitations);
    }
    let verdict = if blockers.is_empty() {
        if phase == "plan" {
            "PLANNED"
        } else if limitations.is_empty() {
            "PASS"
        } else {
            "REVIEW"
        }
    } else {
        "BLOCKED"
    };
    Assessment {
        verdict,
        blockers,
        blocker_evidence,
        limitations,
    }
}

fn assess_repository_checks(
    checks: &VerificationChecks,
    blockers: &mut Vec<String>,
    evidence: &mut Vec<Value>,
    limitations: &mut Vec<String>,
) {
    assess_audit(&checks.audit, blockers, evidence, limitations);
    match checks.architecture["state"].as_str().unwrap_or("FAILED") {
        "BLOCKED" => {
            blockers.push("new architecture-contract violations were found".to_owned());
            let findings = checks.architecture["new"]
                .as_array()
                .into_iter()
                .flatten()
                .take(WITNESSES)
                .map(|row| {
                    json!({
                        "fingerprint": row["fingerprint"],
                        "rule": row["rule"]["id"],
                        "reason": row["category"],
                        "at": row["edge"]["provenance"]["span"],
                    })
                })
                .collect::<Vec<_>>();
            evidence.push(json!({"check": "architecture", "total": checks.architecture["new_total"], "findings": findings}));
        }
        "PASS" | "NOT_APPLICABLE" => {}
        _ => limitations.push(
            "architecture contract is not configured or verification is incomplete".to_owned(),
        ),
    }
    if checks.duplicates["state"] == "REVIEW" {
        limitations.push("duplicate ratchet requires review".to_owned());
    }
    if checks.api_contract["state"] == "REVIEW" {
        blockers.push("cross-repository API contract mismatches were found".to_owned());
        evidence.push(
            json!({"check": "apiContract", "verdict": checks.api_contract["evidence"]["verdict"]}),
        );
    }
}

fn assess_audit(
    audit: &Value,
    blockers: &mut Vec<String>,
    evidence: &mut Vec<Value>,
    limitations: &mut Vec<String>,
) {
    let debt = &audit["debt"];
    let new = debt["counts"]["new"].as_u64().unwrap_or(0);
    // A finding the baseline lists is old; one it does not list is new only
    // when the baseline list is complete. A cut candidate list is a lower
    // bound, so the findings it does hold still block.
    let comparable = debt["comparison"]["present"] == true && debt["baseline_truncated"] != true;
    if !comparable || debt["candidate_truncated"] == true {
        limitations
            .push("health findings could not be fully compared with the baseline".to_owned());
    }
    if comparable && new > 0 {
        blockers.push(format!(
            "{new} new health finding(s) compared with the baseline"
        ));
        let findings = debt["findings"]
            .as_array()
            .into_iter()
            .flatten()
            .take(WITNESSES)
            .map(|row| {
                let mut finding = ["id", "rule", "severity", "file", "line", "message"]
                    .into_iter()
                    .filter_map(|key| row.get(key).map(|value| (key.to_owned(), value.clone())))
                    .collect::<Map<String, Value>>();
                if let Some(members) = row["members"].as_array() {
                    finding.insert(
                        "cycle_members".to_owned(),
                        json!(members.iter().take(WITNESSES).collect::<Vec<_>>()),
                    );
                    finding.insert("cycle_members_total".to_owned(), json!(members.len()));
                }
                finding
            })
            .collect::<Vec<_>>();
        evidence.push(json!({"check": "audit", "total": new, "findings": findings}));
    } else if comparable && audit["status"] == "REVIEW" {
        limitations.push(
            "health audit requests review without new findings in the compared categories"
                .to_owned(),
        );
    }
}

fn assess_tests(tests: &TestEvidence, limitations: &mut Vec<String>) {
    if !tests.requested.is_empty() {
        limitations.push("requested tests were not executed by the process-free core".to_owned());
    } else if !tests.suggested.is_empty() {
        limitations.push("affected tests were identified but not executed".to_owned());
    }
    if tests.value["selection"]["unconfirmed_symbols_total"]
        .as_u64()
        .unwrap_or(0)
        > 0
    {
        limitations
            .push("some changed symbols have no static call path from a test suite".to_owned());
    }
    if tests.value["selection"]["unresolved_scope_total"]
        .as_u64()
        .unwrap_or(0)
        > 0
        || tests.value["selection"]["reason"] == "candidate_revision_unavailable"
    {
        limitations.push("part of the change could not be analyzed for test selection".to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::assess_audit;
    use blazingly_json::{Value, json};

    fn run(baseline_truncated: bool, candidate_truncated: bool) -> (Vec<String>, Vec<String>) {
        let audit = json!({"status": "REVIEW", "debt": {
            "comparison": {"present": true},
            "baseline_truncated": baseline_truncated,
            "candidate_truncated": candidate_truncated,
            "counts": {"new": 1},
            "findings": [{"id": "a", "rule": "r", "file": "f.js", "line": 1}]
        }});
        let (mut blockers, mut evidence, mut limitations) =
            (Vec::new(), Vec::<Value>::new(), Vec::new());
        assess_audit(&audit, &mut blockers, &mut evidence, &mut limitations);
        (blockers, limitations)
    }

    #[test]
    fn a_cut_candidate_list_still_blocks_on_the_new_findings_it_holds() {
        let (blockers, limitations) = run(false, true);
        assert_eq!(blockers.len(), 1, "{blockers:?}");
        assert_eq!(limitations.len(), 1, "{limitations:?}");
    }

    #[test]
    fn a_cut_baseline_list_is_a_limitation_and_never_a_blocker() {
        let (blockers, limitations) = run(true, false);
        assert!(blockers.is_empty(), "{blockers:?}");
        assert_eq!(limitations.len(), 1, "{limitations:?}");
    }

    #[test]
    fn complete_lists_block_without_a_limitation() {
        let (blockers, limitations) = run(false, false);
        assert_eq!(blockers.len(), 1, "{blockers:?}");
        assert!(limitations.is_empty(), "{limitations:?}");
    }
}
