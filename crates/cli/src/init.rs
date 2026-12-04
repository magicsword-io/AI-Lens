//! `init` and `uninstall`: one-step, reversible client setup.
//!
//! Safety properties (each covered by tests here or in `scripts/init_smoke.py`):
//! * Only entries whose command invokes `aiguard ... hook --agent <this agent>` are
//!   ever replaced or removed; every other setting and hook is preserved.
//! * Re-running `init` is idempotent. A file that is not valid JSON is never touched.
//! * Changed files are backed up first and written atomically (symlinks are followed).
//! * Nothing is written without confirmation (`--yes`) and `--dry-run` writes nothing.

use crate::{
    activate, config_snippet,
    loader::{library_name, Engine},
    state::{absolute, State},
    Agent,
};
use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};
use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

const DEFAULT_RULES: &str = include_str!("../../../examples/rules/default.yaml");
const ALL: [Agent; 7] = [
    Agent::Claude,
    Agent::Codex,
    Agent::Gemini,
    Agent::Cursor,
    Agent::Copilot,
    Agent::Hermes,
    Agent::Cowork,
];

/// Where a client keeps its hook settings, or `None` when aiguard cannot edit them safely.
struct Layout {
    home: PathBuf,
    copilot_home: PathBuf,
}
impl Layout {
    fn new(home: Option<&Path>) -> Result<Self> {
        let (home, copilot_home) = match home {
            Some(dir) => {
                // Hooks run from the agent's own working directory: paths must be absolute.
                let dir = absolute(dir)?;
                let copilot = dir.join(".copilot");
                (dir, copilot)
            }
            None => {
                let home = home_dir()?;
                let copilot = env::var_os("COPILOT_HOME")
                    .filter(|v| !v.is_empty())
                    .map_or_else(|| home.join(".copilot"), PathBuf::from);
                (home, copilot)
            }
        };
        Ok(Self { home, copilot_home })
    }
    fn data(&self) -> PathBuf {
        self.home.join(".aiguard")
    }
    /// The client's own folder; its presence means the client is probably installed.
    fn client_dir(&self, agent: Agent) -> Option<PathBuf> {
        Some(match agent {
            Agent::Claude => self.home.join(".claude"),
            Agent::Codex => self.home.join(".codex"),
            Agent::Gemini => self.home.join(".gemini"),
            Agent::Cursor => self.home.join(".cursor"),
            Agent::Copilot => self.copilot_home.clone(),
            Agent::Hermes | Agent::Cowork => return None,
        })
    }
    fn settings(&self, agent: Agent) -> Option<PathBuf> {
        let dir = self.client_dir(agent)?;
        Some(match agent {
            Agent::Claude | Agent::Gemini => dir.join("settings.json"),
            Agent::Codex | Agent::Cursor => dir.join("hooks.json"),
            // Copilot loads every JSON file in this folder, so aiguard gets its own file.
            Agent::Copilot => dir.join("hooks").join("aiguard.json"),
            Agent::Hermes | Agent::Cowork => return None,
        })
    }
}

fn home_dir() -> Result<PathBuf> {
    let vars: [&str; 2] = if cfg!(windows) {
        ["USERPROFILE", "HOME"]
    } else {
        ["HOME", "USERPROFILE"]
    };
    vars.into_iter()
        .filter_map(env::var_os)
        .find(|v| !v.is_empty())
        .map(PathBuf::from)
        .context("cannot find your home folder; pass --home DIR")
}

fn manual_note(agent: Agent) -> &'static str {
    match agent {
        Agent::Hermes => "edit config.yaml by hand: run `aiguard config --agent hermes` and follow docs/agents.md#hermes-agent",
        _ => "upload the Cowork plugin in Claude Desktop: see examples/cowork-plugin/README.md",
    }
}

fn after_install(agent: Agent) -> &'static str {
    match agent {
        Agent::Codex => "REQUIRED: run `codex`, type /hooks and trust the aiguard hooks. Until you do, Codex silently skips them",
        Agent::Gemini => "review the hooks with /hooks panel",
        _ => "",
    }
}

fn label(agent: Agent) -> &'static str {
    match agent {
        Agent::Claude => "Claude Code",
        Agent::Codex => "Codex",
        Agent::Hermes => "Hermes",
        Agent::Gemini => "Gemini CLI",
        Agent::Cursor => "Cursor",
        Agent::Copilot => "GitHub Copilot CLI",
        Agent::Cowork => "Claude Cowork",
    }
}

// ---------------------------------------------------------------- merging

/// True when `program` names the aiguard executable (a bare name or a path ending in it).
fn is_lens_program(program: &str) -> bool {
    let program = program.trim();
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let name = name.trim_matches(['\'', '"']);
    matches!(name, "aiguard" | "aiguard.exe")
}

/// The executable part of a generated command string: everything before ` --state `,
/// minus an optional PowerShell call operator. It must be a single (quoted) token, so
/// a user's wrapper such as `bash -c "audit && aiguard ..."` is never mistaken for aiguard.
fn command_program(command: &str) -> Option<&str> {
    let head = command.split(" --state ").next()?;
    let head = head.strip_prefix("& ").unwrap_or(head).trim();
    let quoted = ['\'', '"']
        .iter()
        .any(|q| head.starts_with(*q) && head.ends_with(*q));
    (quoted || !head.contains(char::is_whitespace)).then_some(head)
}

/// True when `item` is a hook command that invokes aiguard for this agent.
fn ours(item: &Value, agent: Agent) -> bool {
    let name = agent.name();
    if let Some(command) = item["command"].as_str() {
        if command_program(command).is_some_and(is_lens_program)
            && command.contains(&format!("hook --agent {name}"))
        {
            return true;
        }
    }
    // Direct-argv form (Copilot `exec`, Cowork `command` + `args`).
    let program = item["exec"].as_str().or_else(|| item["command"].as_str());
    let words: Vec<&str> = item["args"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    program.is_some_and(is_lens_program) && words.windows(3).any(|w| w == ["hook", "--agent", name])
}

/// Remove this agent's aiguard entries. Returns true if anything was removed.
fn strip(root: &mut Map<String, Value>, agent: Agent) -> bool {
    let mut removed = false;
    let Some(hooks) = root.get_mut("hooks").and_then(Value::as_object_mut) else {
        return false;
    };
    for entries in hooks.values_mut() {
        let Some(list) = entries.as_array_mut() else {
            continue;
        };
        let mut kept = Vec::with_capacity(list.len());
        for entry in list.drain(..) {
            match entry["hooks"].as_array() {
                // Nested form: a matcher group holding a `hooks` list.
                Some(inner) => {
                    let left: Vec<Value> =
                        inner.iter().filter(|h| !ours(h, agent)).cloned().collect();
                    if left.len() == inner.len() {
                        kept.push(entry);
                    } else {
                        removed = true;
                        if !left.is_empty() {
                            let mut group = entry.clone();
                            group["hooks"] = Value::Array(left);
                            kept.push(group);
                        }
                    }
                }
                None if ours(&entry, agent) => removed = true,
                None => kept.push(entry),
            }
        }
        *list = kept;
    }
    if removed {
        hooks.retain(|_, v| !v.as_array().is_some_and(Vec::is_empty));
        if hooks.is_empty() {
            root.remove("hooks");
        }
    }
    removed
}

/// Merge `snippet` into `existing`, replacing earlier aiguard entries for `agent`.
fn merge(existing: Value, snippet: &Value, agent: Agent) -> Result<Value> {
    let mut doc = existing;
    let root = doc
        .as_object_mut()
        .context("the settings file must contain a JSON object")?;
    let snippet = snippet
        .as_object()
        .context("config snippet is not an object")?;
    for (key, value) in snippet.iter().filter(|(k, _)| *k != "hooks") {
        match root.get(key) {
            None => {
                root.insert(key.clone(), value.clone());
            }
            Some(current) if current == value => {}
            Some(current) => bail!("`{key}` is {current} here but aiguard needs {value}"),
        }
    }
    strip(root, agent);
    let hooks = root
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .context("`hooks` in the settings file must be an object")?;
    for (event, entries) in snippet["hooks"]
        .as_object()
        .context("snippet has no hooks")?
    {
        let list = hooks
            .entry(event.clone())
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .with_context(|| format!("`hooks.{event}` must be a list"))?;
        list.extend(entries.as_array().cloned().unwrap_or_default());
    }
    Ok(doc)
}

fn count_entries(doc: &Value, agent: Agent) -> usize {
    let mut n = 0;
    for list in doc["hooks"]
        .as_object()
        .into_iter()
        .flat_map(|h| h.values())
    {
        for entry in list.as_array().into_iter().flatten() {
            match entry["hooks"].as_array() {
                Some(inner) => n += inner.iter().filter(|h| ours(h, agent)).count(),
                None => n += usize::from(ours(entry, agent)),
            }
        }
    }
    n
}

// ------------------------------------------------------------- file access

struct Loaded {
    text: String,
    doc: Value,
    exists: bool,
}

fn read_settings(path: &Path) -> Result<Loaded> {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(Loaded {
                text: String::new(),
                doc: json!({}),
                exists: false,
            })
        }
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
    };
    if bytes.len() > 4 * 1024 * 1024 {
        bail!("{} is unexpectedly large", path.display());
    }
    let text =
        String::from_utf8(bytes).with_context(|| format!("{} is not UTF-8", path.display()))?;
    let trimmed = text.trim_start_matches('\u{feff}');
    let doc = if trimmed.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(trimmed).with_context(|| {
            format!(
                "{} is not plain JSON (comments or trailing commas?), so aiguard will not rewrite it",
                path.display()
            )
        })?
    };
    Ok(Loaded {
        text,
        doc,
        exists: true,
    })
}

fn render(doc: &Value) -> Result<String> {
    Ok(serde_json::to_string_pretty(doc)? + "\n")
}

/// Back up (if the file exists), then replace it atomically. Follows symlinks.
fn write_settings(path: &Path, text: &str) -> Result<Option<PathBuf>> {
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let dir = target.parent().context("settings path has no parent")?;
    fs::create_dir_all(dir)?;
    let mut backup = None;
    if target.exists() {
        let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
        let name = target.file_name().context("settings path has no name")?;
        // Never overwrite an earlier backup: it may hold the only pre-aiguard copy.
        let mut copy = dir.join(format!("{}.aiguard-{stamp}.bak", name.to_string_lossy()));
        let mut n = 1;
        while copy.exists() {
            n += 1;
            copy = dir.join(format!(
                "{}.aiguard-{stamp}-{n}.bak",
                name.to_string_lossy()
            ));
        }
        fs::copy(&target, &copy).with_context(|| format!("cannot back up {}", target.display()))?;
        backup = Some(copy);
    }
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(text.as_bytes())?;
    temp.as_file().sync_all()?;
    if let Ok(meta) = fs::metadata(&target) {
        let _ = fs::set_permissions(temp.path(), meta.permissions());
    }
    temp.persist(&target)
        .with_context(|| format!("cannot write {}", target.display()))?;
    Ok(backup)
}

/// Copy the executable and engine beside each other into `bin`, so hooks keep working
/// after the download folder is deleted. Both files are staged first and swapped in
/// together; if any swap fails the previous pair is restored, so a hook never sees a
/// new executable with an old engine. Returns the installed executable path.
fn install_binaries(bin: &Path) -> Result<PathBuf> {
    let exe = env::current_exe()?;
    let lib = exe
        .parent()
        .context("missing executable directory")?
        .join(library_name());
    fs::create_dir_all(bin)?;
    let mut pending: Vec<(PathBuf, PathBuf)> = Vec::new(); // (staged, destination)
    for source in [&exe, &lib] {
        let dest = bin.join(source.file_name().context("bad file name")?);
        if same_file::is_same_file(source, &dest).unwrap_or(false) {
            continue;
        }
        if fs::read(source)? == fs::read(&dest).unwrap_or_default() {
            continue;
        }
        let staged = dest.with_extension("new");
        if let Err(e) = fs::copy(source, &staged) {
            for (staged, _) in &pending {
                let _ = fs::remove_file(staged);
            }
            return Err(e).with_context(|| format!("cannot copy {}", source.display()));
        }
        pending.push((staged, dest));
    }
    // Renaming a file that is in use works on every OS (Windows refuses only to
    // overwrite or delete it), so move the old file aside, then move the new one in.
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new(); // (old copy, destination)
    let mut failure = None;
    for (staged, dest) in &pending {
        let old = dest.with_extension("old");
        let _ = fs::remove_file(&old);
        let step = (|| -> io::Result<()> {
            if dest.exists() {
                fs::rename(dest, &old)?;
                moved.push((old.clone(), dest.clone()));
            }
            fs::rename(staged, dest)
        })();
        if let Err(e) = step {
            failure = Some((dest.clone(), e));
            break;
        }
    }
    if let Some((dest, error)) = failure {
        for (old, dest) in moved.iter().rev() {
            let _ = fs::remove_file(dest);
            let _ = fs::rename(old, dest);
        }
        for (staged, _) in &pending {
            let _ = fs::remove_file(staged);
        }
        return Err(error).with_context(|| {
            format!(
                "cannot replace {} (is an agent using it? close it and retry); the previous install was kept",
                dest.display()
            )
        });
    }
    for (old, _) in &moved {
        let _ = fs::remove_file(old); // may fail while still loaded; harmless
    }
    Ok(bin.join(exe.file_name().context("bad executable name")?))
}

fn confirm(yes: bool) -> Result<bool> {
    if yes {
        return Ok(true);
    }
    if !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        bail!("not an interactive terminal: re-run with --yes to apply or --dry-run to preview");
    }
    print!("Apply these changes? [y/N] ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

/// Full path, for commands the user may copy and paste.
fn shown(path: &Path) -> String {
    path.display().to_string()
}

/// Path for reading only: the home folder becomes `~`. Never use in a command.
fn tidy(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.display().to_string().replace('\\', "/")),
        Err(_) => shown(path),
    }
}

// ---------------------------------------------------------------- commands

struct Install {
    agent: Agent,
    path: PathBuf,
    text: String,
    existed: bool,
    changed: bool,
    entries: usize,
}

pub fn init(agents: &[Agent], home: Option<&Path>, yes: bool, dry_run: bool) -> Result<()> {
    let layout = Layout::new(home)?;
    let data = layout.data();
    let (bin, state_dir) = (data.join("bin"), data.join("state"));
    let (events, rules) = (data.join("events.jsonl"), data.join("rules.yaml"));
    let engine = Engine::load()?;

    let explicit = !agents.is_empty();
    let chosen: Vec<Agent> = if explicit {
        ALL.iter()
            .copied()
            .filter(|a| agents.iter().any(|b| b.name() == a.name()))
            .collect()
    } else {
        ALL.iter()
            .copied()
            .filter(|a| layout.client_dir(*a).is_some_and(|d| d.is_dir()))
            .collect()
    };
    if chosen.is_empty() {
        bail!(
            "no supported client found under {}.\n  Install one (Claude Code, Codex, Gemini CLI, Cursor, \
             Copilot CLI) and run again, or name it: aiguard init --agent claude",
            layout.home.display()
        );
    }

    // Plan everything (and surface any unreadable settings) before writing anything.
    let installed_exe = bin.join(
        env::current_exe()?
            .file_name()
            .context("bad executable name")?,
    );
    let mut plans = Vec::new();
    let mut manual = Vec::new();
    for agent in chosen {
        let Some(path) = layout.settings(agent) else {
            manual.push(agent);
            continue;
        };
        let snippet = config_snippet(&engine, agent, None, &installed_exe, &state_dir)?;
        let loaded = read_settings(&path).with_context(|| {
            format!(
                "{} was not changed. Skip it with --agent (naming the other clients), or merge by hand: see docs/manual-setup.md",
                label(agent)
            )
        })?;
        let merged = merge(loaded.doc, &snippet, agent)?;
        let text = render(&merged)?;
        plans.push(Install {
            agent,
            existed: loaded.exists,
            changed: text != loaded.text,
            entries: count_entries(&merged, agent),
            path,
            text,
        });
    }
    if plans.is_empty() {
        for agent in &manual {
            println!("{}: {}", label(*agent), manual_note(*agent));
        }
        bail!("nothing aiguard can set up automatically for the selected client(s)");
    }

    let t = |p: &Path| tidy(p, &layout.home);
    println!("AI Agent Guardrails will set up:\n");
    println!("  Install      {}", t(&data));
    println!("  Events log   {}", t(&events));
    println!("  Rules        {}  (default policy)\n", t(&rules));
    println!("Client settings:");
    for plan in &plans {
        let note = match (plan.changed, plan.existed) {
            (false, _) => "already set up, no change".to_string(),
            (true, true) => format!("add {} hooks; backup saved first", plan.entries),
            (true, false) => format!("create with {} hooks", plan.entries),
        };
        println!("  {:<19} {}  ({note})", label(plan.agent), t(&plan.path));
    }
    for agent in &manual {
        println!("  {:<19} skipped: {}", label(*agent), manual_note(*agent));
    }
    println!();
    if dry_run {
        println!("Dry run: nothing was written.");
        return Ok(());
    }
    if !confirm(yes)? {
        println!("Cancelled. Nothing was written.");
        return Ok(());
    }

    install_binaries(&bin)?;
    fs::create_dir_all(&data)?;
    if !rules.exists() {
        fs::write(&rules, DEFAULT_RULES).context("cannot write default rules")?;
    }
    // Keep the user's content-capture choice if aiguard was already set up here.
    let capture = State::open(&state_dir)?
        .config()?
        .is_some_and(|c| c.capture_content);
    activate(&engine, &state_dir, &events, &rules, capture)?;
    let mut backups = Vec::new();
    for plan in plans.iter().filter(|p| p.changed) {
        backups.extend(write_settings(&plan.path, &plan.text)?);
    }

    println!("Done. aiguard is on.\n");
    for backup in &backups {
        println!("  backup: {}", t(backup));
    }
    let names: Vec<&str> = plans.iter().map(|p| label(p.agent)).collect();
    println!("Next:");
    println!(
        "  1. Restart {} and approve the new hooks if asked.",
        join_names(&names)
    );
    for plan in plans.iter().filter(|p| !after_install(p.agent).is_empty()) {
        println!("     {}: {}", label(plan.agent), after_install(plan.agent));
    }
    println!("  2. Try it: ask the agent to create a file named .env. aiguard should block it.");
    println!("  3. Watch events: {}", tail_hint(&events));
    // PowerShell needs the call operator to run a quoted path; POSIX shells do not.
    let guard = if cfg!(windows) {
        format!("& \"{}\"", shown(&installed_exe))
    } else {
        format!("\"{}\"", shown(&installed_exe))
    };
    println!(
        "\nEdited the rules? Check them first (a broken file blocks every tool call):\n  {guard} rules-check --rules \"{}\"",
        shown(&rules)
    );
    println!(
        "Check status: {guard} --state \"{}\" status",
        shown(&state_dir)
    );
    println!("Turn off:     {guard} uninstall");
    Ok(())
}

fn join_names(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {}", rest.join(", "), last),
    }
}

fn tail_hint(events: &Path) -> String {
    if cfg!(windows) {
        format!("Get-Content \"{}\" -Wait", events.display())
    } else {
        format!("tail -f \"{}\"", events.display())
    }
}

/// What `uninstall` will do to one settings file.
enum Removal {
    Rewrite(String),
    Delete,
}

pub fn uninstall(agents: &[Agent], home: Option<&Path>, yes: bool, dry_run: bool) -> Result<()> {
    let layout = Layout::new(home)?;
    let explicit = !agents.is_empty();
    let mut plans: Vec<(Agent, PathBuf, Removal, usize)> = Vec::new();
    let mut skipped: Vec<(Agent, PathBuf, String)> = Vec::new();
    for agent in ALL {
        if explicit && !agents.iter().any(|b| b.name() == agent.name()) {
            continue;
        }
        let Some(path) = layout.settings(agent) else {
            continue;
        };
        let loaded = match read_settings(&path) {
            Ok(loaded) => loaded,
            Err(error) => {
                skipped.push((agent, path, format!("{error:#}")));
                continue;
            }
        };
        if !loaded.exists {
            continue;
        }
        let found = count_entries(&loaded.doc, agent);
        if found == 0 {
            continue;
        }
        let mut doc = loaded.doc;
        let root = doc
            .as_object_mut()
            .context("settings must be a JSON object")?;
        strip(root, agent);
        // aiguard's own file (Copilot) goes away once nothing else is left in it.
        let only_lens = root.keys().all(|k| k == "version") && !root.contains_key("hooks");
        let removal = if matches!(agent, Agent::Copilot) && only_lens {
            Removal::Delete
        } else {
            Removal::Rewrite(render(&doc)?)
        };
        plans.push((agent, path, removal, found));
    }
    println!("AI Agent Guardrails will remove its hooks from:\n");
    if plans.is_empty() {
        println!("  (nothing: no aiguard hooks found in client settings)");
    }
    for (agent, path, _, found) in &plans {
        println!(
            "  {:<19} {}  ({found} hooks)",
            label(*agent),
            tidy(path, &layout.home)
        );
    }
    for (agent, path, why) in &skipped {
        println!(
            "  {:<19} {}  SKIPPED: {why}",
            label(*agent),
            tidy(path, &layout.home)
        );
    }
    println!();
    if dry_run {
        println!("Dry run: nothing was written.");
        return Ok(());
    }
    let state_dir = layout.data().join("state");
    // Collection is turned off only when every client was considered and none was skipped.
    let disable = !explicit && skipped.is_empty() && state_dir.is_dir();
    if plans.is_empty() && !disable {
        return Ok(());
    }
    if !confirm(yes)? {
        println!("Cancelled. Nothing was changed.");
        return Ok(());
    }
    let mut backups = Vec::new();
    for (_, path, removal, _) in &plans {
        match removal {
            Removal::Rewrite(text) => backups.extend(write_settings(path, text)?),
            Removal::Delete => fs::remove_file(path)
                .with_context(|| format!("cannot delete {}", path.display()))?,
        }
    }
    if disable {
        let state = State::open(&state_dir)?;
        if let Some(mut config) = state.config()? {
            config.enabled = false;
            state.write(&config)?;
        }
    }
    println!(
        "Done. aiguard hooks removed{}.",
        if disable {
            " and collection turned off"
        } else {
            ""
        }
    );
    for backup in &backups {
        println!("  backup: {}", tidy(backup, &layout.home));
    }
    if !skipped.is_empty() {
        println!(
            "Some files could not be read, so their hooks (if any) remain and collection stays on."
        );
        println!("Fix or remove the entries by hand, then run uninstall again.");
    } else if !explicit {
        println!(
            "Events and rules were kept in {}. Hooks you set up by hand (Hermes, Cowork, project files) can remain; they stay inert while collection is off.",
            tidy(&layout.data(), &layout.home)
        );
        println!("Deleting only events.jsonl and rules.yaml is safe. Do not delete bin/ or state/ while any aiguard hook remains.");
    } else {
        println!("Collection is still on for your other clients. Run `uninstall` with no --agent to turn it off.");
    }
    println!("Restart the client(s) so they stop calling aiguard.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guard(agent: &str, event: &str) -> Value {
        json!({"type":"command","command":format!("'/x/aiguard' --state '/s' hook --agent {agent} --event {event}")})
    }
    fn nested(agent: &str, event: &str) -> Value {
        json!({"hooks":{event:[{"hooks":[guard(agent, event)]}]}})
    }

    #[test]
    fn merge_preserves_foreign_settings_and_hooks() {
        let existing = json!({
            "theme":"dark",
            "hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"my-linter"}]}]}
        });
        let merged = merge(existing, &nested("claude", "PreToolUse"), Agent::Claude).unwrap();
        assert_eq!(merged["theme"], "dark");
        let groups = merged["hooks"]["PreToolUse"].as_array().unwrap();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0]["hooks"][0]["command"], "my-linter");
        assert_eq!(count_entries(&merged, Agent::Claude), 1);
    }

    #[test]
    fn merge_is_idempotent_and_replaces_stale_lens_entries() {
        let snippet = nested("claude", "PreToolUse");
        let stale = json!({"hooks":{"Stop":[{"hooks":[guard("claude","Stop")]}]}});
        let once = merge(stale, &snippet, Agent::Claude).unwrap();
        assert!(once["hooks"].get("Stop").is_none(), "stale event removed");
        let twice = merge(once.clone(), &snippet, Agent::Claude).unwrap();
        assert_eq!(once, twice);
    }

    #[test]
    fn merge_keeps_other_agents_lens_entries() {
        let existing = nested("codex", "PreToolUse");
        let merged = merge(existing, &nested("claude", "PreToolUse"), Agent::Claude).unwrap();
        assert_eq!(count_entries(&merged, Agent::Codex), 1);
        assert_eq!(count_entries(&merged, Agent::Claude), 1);
    }

    #[test]
    fn flat_form_and_version_are_handled() {
        let snippet = json!({"version":1,"hooks":{"preToolUse":[guard("cursor","preToolUse")]}});
        let user = json!({"version":1,"hooks":{"preToolUse":[{"command":"mine"}]}});
        let merged = merge(user, &snippet, Agent::Cursor).unwrap();
        assert_eq!(merged["hooks"]["preToolUse"].as_array().unwrap().len(), 2);
        assert!(merge(json!({"version":2}), &snippet, Agent::Cursor).is_err());
    }

    #[test]
    fn strip_removes_only_lens_and_cleans_up_empties() {
        let mut doc = merge(
            json!({"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"mine"}]}]}}),
            &nested("claude", "PreToolUse"),
            Agent::Claude,
        )
        .unwrap();
        assert!(strip(doc.as_object_mut().unwrap(), Agent::Claude));
        assert_eq!(doc["hooks"]["PreToolUse"][0]["hooks"][0]["command"], "mine");
        let mut only = merge(json!({}), &nested("claude", "Stop"), Agent::Claude).unwrap();
        assert!(strip(only.as_object_mut().unwrap(), Agent::Claude));
        assert_eq!(only, json!({}));
        assert!(!strip(only.as_object_mut().unwrap(), Agent::Claude));
    }

    #[test]
    fn argv_form_is_recognized() {
        let copilot = json!({"type":"command","exec":"/h/.aiguard/bin/aiguard",
            "args":["--state","/s","hook","--agent","copilot","--event","preToolUse"]});
        assert!(ours(&copilot, Agent::Copilot));
        assert!(!ours(&copilot, Agent::Claude));
        let foreign = json!({"command":"other-tool","args":["hook","--agent","copilot"]});
        assert!(!ours(&foreign, Agent::Copilot));
    }

    #[test]
    fn unparseable_or_malformed_settings_are_rejected() {
        assert!(merge(json!([]), &nested("claude", "Stop"), Agent::Claude).is_err());
        assert!(merge(
            json!({"hooks":[]}),
            &nested("claude", "Stop"),
            Agent::Claude
        )
        .is_err());
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        fs::write(&file, "{ // comment\n}").unwrap();
        assert!(read_settings(&file).is_err());
        fs::write(&file, "\u{feff}{\"a\":1}").unwrap();
        assert_eq!(read_settings(&file).unwrap().doc["a"], 1);
        fs::write(&file, "  \n").unwrap();
        assert_eq!(read_settings(&file).unwrap().doc, json!({}));
    }

    #[test]
    fn write_backs_up_and_follows_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.json");
        fs::write(&real, "{}").unwrap();
        let link = dir.path().join("link.json");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&real, &link).unwrap();
            let backup = write_settings(&link, "{\"a\":1}\n").unwrap().unwrap();
            assert!(fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink());
            assert_eq!(fs::read_to_string(&real).unwrap(), "{\"a\":1}\n");
            assert_eq!(fs::read_to_string(backup).unwrap(), "{}");
        }
        #[cfg(not(unix))]
        {
            let _ = link;
            assert!(write_settings(&real, "{\"a\":1}\n").unwrap().is_some());
        }
    }

    #[test]
    fn user_wrappers_and_lookalikes_are_not_mistaken_for_lens() {
        let wrapper = json!({"command":"bash -c \"my-audit && '/x/aiguard' --state '/s' hook --agent claude --event Stop\""});
        assert!(!ours(&wrapper, Agent::Claude));
        let other = json!({"command":"/opt/aiguard-tools/runner --state s hook --agent claude"});
        assert!(!ours(&other, Agent::Claude));
        let windows = json!({"command":"& 'C:\\Users\\a b\\.aiguard\\bin\\aiguard.exe' --state 'C:\\s' hook --agent claude --event Stop"});
        assert!(ours(&windows, Agent::Claude));
        let hermes_win =
            json!({"command":"\"C:\\x\\aiguard.exe\" --state \"C:\\s\" hook --agent hermes"});
        assert!(ours(&hermes_win, Agent::Hermes));
        let apostrophe = json!({"command":"'/home/o'\"'\"'x/aiguard' --state '/s' hook --agent codex --event Stop"});
        assert!(ours(&apostrophe, Agent::Codex));
    }

    #[test]
    fn copilot_file_keeps_foreign_hooks() {
        let snippet = json!({"version":1,"hooks":{"preToolUse":[{"type":"command","exec":"/h/.aiguard/bin/aiguard",
            "args":["--state","/s","hook","--agent","copilot","--event","preToolUse"]}]}});
        let mine = json!({"version":1,"hooks":{"preToolUse":[{"type":"command","exec":"my-tool","args":[]}]}});
        let mut merged = merge(mine, &snippet, Agent::Copilot).unwrap();
        assert_eq!(merged["hooks"]["preToolUse"].as_array().unwrap().len(), 2);
        strip(merged.as_object_mut().unwrap(), Agent::Copilot);
        assert_eq!(merged["hooks"]["preToolUse"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn backups_never_overwrite_each_other() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        fs::write(&file, "original").unwrap();
        let first = write_settings(&file, "one").unwrap().unwrap();
        let second = write_settings(&file, "two").unwrap().unwrap();
        assert_ne!(first, second);
        assert_eq!(fs::read_to_string(first).unwrap(), "original");
        assert_eq!(fs::read_to_string(second).unwrap(), "one");
    }

    #[test]
    fn relative_home_becomes_absolute() {
        let layout = Layout::new(Some(Path::new("rel/home"))).unwrap();
        assert!(layout.home.is_absolute() && layout.data().is_absolute());
        assert!(layout.settings(Agent::Claude).unwrap().is_absolute());
    }

    #[test]
    fn layout_paths_follow_each_clients_convention() {
        // "/h" is drive-relative on Windows, so compare paths below the resolved home.
        let layout = Layout::new(Some(Path::new("/h"))).unwrap();
        let tail = |a| {
            layout
                .settings(a)
                .unwrap()
                .strip_prefix(&layout.home)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        };
        assert_eq!(tail(Agent::Claude), ".claude/settings.json");
        assert_eq!(tail(Agent::Codex), ".codex/hooks.json");
        assert_eq!(tail(Agent::Gemini), ".gemini/settings.json");
        assert_eq!(tail(Agent::Cursor), ".cursor/hooks.json");
        assert_eq!(tail(Agent::Copilot), ".copilot/hooks/aiguard.json");
        assert!(
            layout.settings(Agent::Hermes).is_none() && layout.settings(Agent::Cowork).is_none()
        );
    }
}
