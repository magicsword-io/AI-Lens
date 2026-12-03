#!/usr/bin/env python3
"""Exercise `aiguard init` / `uninstall` through the real executable.

Everything happens under a throwaway --home folder: no real client settings are read
or written, and no agent or account is needed. This checks the file edits and the
installed copy's behaviour; it does not prove that any real client loads the hooks
(see docs/verification.md and docs/live-testing.md for that evidence boundary).
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXE = 'aiguard.exe' if os.name == 'nt' else 'aiguard'
DEFAULT_BIN = ROOT / 'target' / 'release' / EXE
checks = []


def check(name, condition, detail=''):
    if not condition:
        raise AssertionError(f'{name} {detail}'.strip())
    checks.append(name)
    print('PASS', name)


def guard(binary, *args, code=0, stdin=None):
    result = subprocess.run([str(binary), *map(str, args)], input=stdin, text=True,
                            capture_output=True, timeout=60, stdin=None if stdin else subprocess.DEVNULL)
    if result.returncode != code:
        raise AssertionError(f'{args}: expected exit {code}, got {result.returncode}\n'
                             f'stdout={result.stdout}\nstderr={result.stderr}')
    return result


def load(path):
    return json.loads(Path(path).read_text(encoding='utf-8'))


def commands(doc, agent):
    """Every command/exec string that invokes aiguard for `agent`."""
    found = []

    def walk(node):
        if isinstance(node, dict):
            text = ' '.join(str(node.get(k, '')) for k in ('command', 'exec')) + ' ' + ' '.join(map(str, node.get('args', [])))
            if 'aiguard' in text and f'--agent {agent}' in text.replace('"', ''):
                found.append(text)
            elif 'aiguard' in text and agent in node.get('args', []):
                found.append(text)
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)
    walk(doc)
    return found


def hook(installed, state, name, tool_input):
    payload = {'hook_event_name': 'PreToolUse', 'session_id': 'init-smoke', 'tool_name': 'Write', 'tool_input': tool_input}
    out = guard(installed, '--state', state, 'hook', '--agent', 'claude', '--event', 'PreToolUse', stdin=json.dumps(payload))
    return json.loads(out.stdout or '{}')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--binary', default=os.environ.get('AIGUARD_BIN', str(DEFAULT_BIN)))
    binary = Path(parser.parse_args().binary).resolve()
    base = Path(tempfile.mkdtemp(prefix='ai guard init '))
    try:
        home = base / 'home'
        for folder in ('.claude', '.codex', '.cursor', '.copilot', '.gemini'):
            (home / folder).mkdir(parents=True)
        user_hook = {'type': 'command', 'command': 'my-linter'}
        claude = home / '.claude' / 'settings.json'
        claude.write_text(json.dumps({'theme': 'dark', 'hooks': {'PreToolUse': [{'matcher': 'Bash', 'hooks': [user_hook]}]}}), encoding='utf-8')
        cursor = home / '.cursor' / 'hooks.json'
        cursor.write_text(json.dumps({'version': 1, 'hooks': {'preToolUse': [{'command': 'mine'}]}}), encoding='utf-8')
        data = home / '.aiguard'

        refusal = guard(binary, 'init', '--home', home, code=1)
        check('init refuses to write without --yes in a non-interactive shell', 'interactive' in refusal.stderr and not data.exists())

        # A file with comments is not plain JSON: it must be refused and left alone.
        gemini = home / '.gemini' / 'settings.json'
        commented = '{ // keep me\n "a": 1 }'
        gemini.write_text(commented, encoding='utf-8')
        guard(binary, 'init', '--home', home, '--yes', code=1)
        check('invalid JSON is refused and nothing at all is written', gemini.read_text(encoding='utf-8') == commented and not data.exists())
        gemini.unlink()

        before = {p: p.read_text(encoding='utf-8') for p in (claude, cursor)}
        dry = guard(binary, 'init', '--home', home, '--dry-run').stdout
        check('dry run reports the plan', 'Dry run' in dry and 'Claude Code' in dry)
        check('dry run writes nothing', not data.exists() and before == {p: p.read_text(encoding='utf-8') for p in (claude, cursor)})

        out = guard(binary, 'init', '--home', home, '--yes').stdout
        check('init prints next steps', 'Done. aiguard is on.' in out and '.env' in out)
        installed = data / 'bin' / EXE
        state = data / 'state'
        check('init installs the executable beside the engine', installed.is_file() and any(p.name.startswith(('aiguard_engine', 'libaiguard_engine')) for p in (data / 'bin').iterdir()))
        check('init writes default rules and an events log', (data / 'rules.yaml').is_file() and (data / 'events.jsonl').is_file())

        doc = load(claude)
        check('claude: foreign setting preserved', doc.get('theme') == 'dark')
        pre = doc['hooks']['PreToolUse']
        check('claude: foreign hook preserved and aiguard hook added', pre[0]['hooks'][0] == user_hook and len(commands(doc, 'claude')) == 27)
        check('claude: hooks point at the installed copy', all(str(installed) in c or str(installed).replace('\\', '\\\\') in c for c in commands(doc, 'claude')))
        check('cursor: foreign hook preserved and aiguard hook added', {'command': 'mine'} in load(cursor)['hooks']['preToolUse'] and len(commands(load(cursor), 'cursor')) == 11)
        check('gemini: file created with its nine events', len(commands(load(gemini), 'gemini')) == 9)
        check('codex: hooks created', len(commands(load(home / '.codex' / 'hooks.json'), 'codex')) == 12)
        copilot = home / '.copilot' / 'hooks' / 'aiguard.json'
        check('copilot: dedicated file with direct argv hooks', len(commands(load(copilot), 'copilot')) == 12)
        check('init backs up a changed file first', any(p.name.startswith('settings.json.aiguard-') for p in claude.parent.iterdir()))

        snapshot = {p: p.read_bytes() for p in (claude, cursor, copilot, home / '.codex' / 'hooks.json', gemini)}
        again = guard(binary, 'init', '--home', home, '--yes').stdout
        check('re-running init is idempotent and reports no change', again.count('already set up') == 5 and snapshot == {p: p.read_bytes() for p in snapshot})

        status = json.loads(guard(installed, '--state', state, 'status').stdout)
        check('installed copy runs and reports enabled state', status['config']['enabled'] is True)
        check('installed copy allows a normal write', hook(installed, state, 'allow', {'file_path': 'hello.txt', 'content': 'x'}) == {})
        denied = hook(installed, state, 'deny', {'file_path': '.env', 'content': 'x'})
        check('installed copy blocks a .env write', denied.get('hookSpecificOutput', {}).get('permissionDecision') == 'deny', str(denied))
        events = [json.loads(line) for line in (data / 'events.jsonl').read_text(encoding='utf-8').splitlines()]
        check('both decisions were logged', [e['decision'] for e in events][-2:] == ['allow', 'block'])

        # Rules are live: an edit applies to the next call, and a broken file fails closed.
        rules_path = data / 'rules.yaml'
        good_rules = rules_path.read_text(encoding='utf-8')
        with rules_path.open('a', encoding='utf-8') as handle:
            handle.write("  - id: smoke-notes\n    path_pattern: '(?i)notes\\.txt$'\n    action: block\n")
        check('edited rules apply to the next hook call without a restart',
              hook(installed, state, 'edit', {'file_path': 'notes.txt'}).get('hookSpecificOutput', {}).get('permissionDecision') == 'deny')
        rules_path.write_text('not: [valid', encoding='utf-8')
        broken = subprocess.run([str(installed), '--state', str(state), 'hook', '--agent', 'claude', '--event', 'PreToolUse'],
                                input=json.dumps({'hook_event_name': 'PreToolUse', 'session_id': 's', 'tool_name': 'Write', 'tool_input': {'file_path': 'hello.txt'}}),
                                text=True, capture_output=True, timeout=60)
        check('a broken rules file fails closed with a native denial',
              json.loads(broken.stdout).get('hookSpecificOutput', {}).get('permissionDecision') == 'deny')
        check('rules-check reports the broken file', guard(installed, 'rules-check', '--rules', rules_path, code=1) is not None)
        rules_path.write_text(good_rules, encoding='utf-8')

        guard(installed, 'uninstall', '--home', home, '--agent', 'claude', '--yes')
        after = load(claude)
        check('uninstall --agent removes only that client and keeps the user hook',
              commands(after, 'claude') == [] and after['hooks']['PreToolUse'][0]['hooks'][0] == user_hook and len(commands(load(cursor), 'cursor')) == 11)
        check('partial uninstall keeps collection on', load(state / 'config.json')['enabled'] is True)

        guard(installed, 'uninstall', '--home', home, '--dry-run')
        check('uninstall dry run changes nothing', len(commands(load(cursor), 'cursor')) == 11)
        guard(installed, 'uninstall', '--home', home, '--yes')
        check('full uninstall removes aiguard hooks and keeps user hooks', commands(load(cursor), 'cursor') == [] and {'command': 'mine'} in load(cursor)['hooks']['preToolUse'])
        check('full uninstall deletes the dedicated Copilot file', not copilot.exists())
        check('full uninstall turns collection off but keeps events', load(state / 'config.json')['enabled'] is False and (data / 'events.jsonl').is_file())
        check('uninstall with nothing to do succeeds', 'nothing' in guard(installed, 'uninstall', '--home', home, '--yes').stdout)

        # Review scenarios: an unreadable sibling file must not block uninstall; a Copilot
        # file that also holds the user's own hooks must keep them; relative --home works.
        home2 = base / 'home2'
        for folder in ('.claude', '.gemini', '.copilot/hooks'):
            (home2 / folder).mkdir(parents=True)
        own = {'type': 'command', 'exec': 'my-tool', 'args': ['--flag']}
        copilot2 = home2 / '.copilot' / 'hooks' / 'aiguard.json'
        copilot2.write_text(json.dumps({'version': 1, 'hooks': {'preToolUse': [own]}}), encoding='utf-8')
        guard(binary, 'init', '--home', home2, '--yes')
        check('copilot: the user\'s own hook in that file survives init',
              own in load(copilot2)['hooks']['preToolUse'] and len(commands(load(copilot2), 'copilot')) == 12)
        commented = '{ // user comment\n "a": 1 }'
        (home2 / '.gemini' / 'settings.json').write_text(commented, encoding='utf-8')
        partial = guard(binary, 'uninstall', '--home', home2, '--yes').stdout
        check('uninstall skips an unreadable file but still removes the rest',
              'SKIPPED' in partial and commands(load(home2 / '.claude' / 'settings.json'), 'claude') == []
              and (home2 / '.gemini' / 'settings.json').read_text(encoding='utf-8') == commented)
        check('uninstall keeps collection on when a file was skipped',
              load(home2 / '.aiguard' / 'state' / 'config.json')['enabled'] is True)
        check('copilot: the user\'s own hook survives uninstall and the file stays',
              copilot2.is_file() and load(copilot2)['hooks']['preToolUse'] == [own])

        cwd = base / 'cwd'
        cwd.mkdir()
        (cwd / 'rel' / '.claude').mkdir(parents=True)
        subprocess.run([str(binary), 'init', '--home', 'rel', '--yes'], cwd=cwd, check=True, capture_output=True, text=True, timeout=60)
        relative = load(cwd / 'rel' / '.claude' / 'settings.json')
        check('a relative --home still writes absolute hook paths',
              all(Path(c.replace("'", '').replace('& ', '').split(' --state')[0].strip()).is_absolute() for c in commands(relative, 'claude')))

        empty = base / 'empty'
        empty.mkdir()
        check('init with no detectable client explains what to do', 'no supported client' in guard(binary, 'init', '--home', empty, '--yes', code=1).stderr)
        check('init for a manual-only client explains the manual path', 'config.yaml' in guard(binary, 'init', '--home', empty, '--agent', 'hermes', '--yes', code=1).stdout)
    finally:
        shutil.rmtree(base, ignore_errors=True)
    print(json.dumps({'passed': len(checks)}))


if __name__ == '__main__':
    try:
        main()
    except AssertionError as error:
        print(f'FAIL {error}', file=sys.stderr)
        sys.exit(1)
