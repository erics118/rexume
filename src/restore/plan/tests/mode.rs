use super::*;

#[test]
fn a_claude_conversation_reopens_in_the_settings_default_mode() -> Result<()> {
    let argv = |records: &[&str]| -> Result<Vec<String>> {
        let dir = tempfile::tempdir()?;
        let transcript = dir.path().join("t.jsonl");
        std::fs::write(&transcript, records.join("\n") + "\n")?;
        let store = Store::open(dir.path())?;
        conversation(&store, "b", "claude", &transcript)?;
        store.conn().execute_batch(
            "INSERT INTO block (lineage, instance_id, fg_pid, status) VALUES ('b', 'i1', 10, 'idle')",
        )?;
        Ok(candidate(store.conn(), store.dir(), "i2", "b")?.plan.argv)
    };
    let resume: Vec<String> = ["claude", "--resume", "b-conversation"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    for mode in ["bypassPermissions", "default", "auto", "acceptEdits"] {
        let prompt = format!(
            r#"{{"type":"user","permissionMode":"{mode}","message":{{"role":"user","content":"Go"}}}}"#
        );
        let entry =
            format!(r#"{{"type":"permission-mode","permissionMode":"{mode}","sessionId":"s"}}"#);
        assert_eq!(argv(&[&prompt, &entry])?, resume, "{mode}");
    }
    assert_eq!(
        argv(&[r#"{"type":"user","message":{"role":"user","content":"Go"}}"#])?,
        resume
    );
    Ok(())
}
