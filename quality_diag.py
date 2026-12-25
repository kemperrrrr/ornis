import json, os, subprocess, tempfile
from pathlib import Path

root = Path.cwd()
rustqual = root / 'third_party/rustqual/target/release/rustqual'

def cmd(args, **kwargs):
    return subprocess.run(args, capture_output=True, text=True, **kwargs)

def emit(name, text):
    for i in range(0, len(text), 2500):
        chunk = text[i:i+2500].replace('%', '%25').replace('\n', '%0A').replace('\r', '%0D')
        print(f'::notice title=diag-{name}-{i//2500}::{chunk}', flush=True)

with tempfile.TemporaryDirectory() as tmp:
    archive = Path(tmp) / 'base.tar'
    base = Path(tmp) / 'base'
    base.mkdir()
    cmd(['git', 'archive', 'origin/master', '-o', str(archive)], cwd=root).check_returncode()
    cmd(['tar', '-xf', str(archive), '-C', str(base)]).check_returncode()
    def fragments(directory):
        result = cmd([str(rustqual), '--json', '--no-fail'], cwd=directory)
        try:
            return json.loads(result.stdout).get('fragments', [])
        except Exception as e:
            emit('rustqual-error', str(e) + result.stdout[:2000] + result.stderr[:2000])
            return []
    before, after = fragments(base), fragments(root)
    def key(g):
        return tuple(sorted((x['file'], x['function_name']) for x in g['entries']))
    b = set(map(key, before))
    new = [g for g in after if key(g) not in b]
    emit('fragments', json.dumps({'base':len(before),'current':len(after),'new':new}, ensure_ascii=False))

result = cmd(['cargo', 'outdated', '--workspace', '--root-deps-only', '--format', 'json'], cwd=root)
lag = []
for line in result.stdout.splitlines():
    try:
        j = json.loads(line)
        for d in j.get('dependencies', []):
            if d.get('latest') and d.get('latest') not in (d.get('compat'), 'Removed') and d.get('compat') != 'Removed':
                lag.append({'root': j.get('name'), **d})
    except Exception:
        pass
emit('outdated', json.dumps(lag, ensure_ascii=False) + '\nstderr=' + result.stderr[-2000:])
result = cmd(['cargo', 'update'], cwd=root)
emit('update', result.stderr[-5000:])
result = cmd(['git', 'diff', '--', 'Cargo.lock'], cwd=root)
emit('lockdiff', result.stdout)
cmd(['git', 'restore', '--', 'Cargo.lock'], cwd=root).check_returncode()
