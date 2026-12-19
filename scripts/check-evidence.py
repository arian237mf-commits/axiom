"""Cross-check the three ledgers, published testing citations and evidence snapshots."""
from pathlib import Path
import re

DOC = Path(__file__).resolve().parents[1] / 'docs'


def table(name, columns):
    result = {}
    for line in (DOC / (name + '.md')).read_text(encoding='utf-8').splitlines():
        if not line.startswith('| '):
            continue
        values = [v.strip() for v in line.strip('|').split('|')]
        if len(values) != columns or not all(values) or values[0] in result:
            raise ValueError(f'Invalid or repeated {name} row {values[0]}')
        result[values[0]] = values[1:]
    return result


def check():
    spec = (DOC / 'SPEC.md').read_text(encoding='utf-8')
    identifiers = set(re.findall(r'\b[A-Z]+-\d\d\b', spec))
    status = table('IMPLEMENTATION_STATUS', 6)
    trace = table('REQUIREMENTS_TRACEABILITY', 7)
    gates = table('RELEASE_READINESS', 7)
    native = table('ENVIRONMENT_BLOCKERS', 7)
    functional = table('FUNCTIONAL_BLOCKERS', 7)
    if native.keys() & functional.keys() or (native | functional) != gates:
        raise ValueError('Blocker lists do not partition the release gates')
    if {k for k, v in gates.items() if v[0]=='ENVIRONMENT_BLOCKED'} != native.keys():
        raise ValueError('Environment-only classification mismatch')
    if not (identifiers == trace.keys() == status.keys() and len(trace) == 156):
        raise ValueError('Requirement sets disagree')
    if {f'AT-{i:02}' for i in range(1,41)} != {k for k in trace if k.startswith('AT-')}:
        raise ValueError('Acceptance case set differs from AT-01 through AT-40')
    rust = (DOC / 'evidence/qa4-rust.txt').read_text(encoding='utf-8')
    browser = (DOC / 'evidence/qa4-browser.txt').read_text(encoding='utf-8')
    cases = set(re.findall(r'^test ([^ ]+) \.\.\. ok$', rust, re.M))
    cases.update('B'+s for s in re.findall(r'✓\s+(\d+) tests/ui.spec.ts',browser))
    browser_rows = re.findall(r'✓\s+(\d+) tests/ui.spec.ts:(\d+):\d+ › (.*?) \(', browser)
    planning = (DOC / 'evidence/qa5-planning.txt').read_text(encoding='utf-8')
    planning += "\n" + (DOC / "evidence/qa51-planning.txt").read_text(encoding="utf-8")
    planning += "\n" + (DOC / "evidence/qa6-academic.txt").read_text(encoding="utf-8")
    planning += "\n" + (DOC / "evidence/qa7-feedback.txt").read_text(encoding="utf-8")
    planning += "\n" + (DOC / "evidence/qa71-data.txt").read_text(encoding="utf-8")
    cases.update(re.findall(r'^test (\S+) \.\.\. ok$',planning,re.M))
    cases.update(re.findall(r'\bV[3456]\b',planning))
    source = (DOC.parent / "tests/ui.spec.ts").read_text(encoding="utf-8").splitlines()
    for code,line,title in re.findall(r'^(B\d+) tests/ui.spec.ts:(\d+) (.+)$',planning,re.M):
        if title not in source[int(line)-1]:
            raise ValueError(f'Planning browser evidence differs at {code}')
        cases.add(code)
    if not browser_rows or f"{len(browser_rows)} passed (" not in browser:
        raise ValueError("Browser count missing")
    for expected, (ordinal, line, title) in enumerate(browser_rows, 1):
        if int(ordinal) != expected or title not in source[int(line)-1]:
            raise ValueError(f'Browser evidence differs at B{ordinal}')
    system = (DOC / 'SYSTEM_SCENARIOS.md').read_text(encoding='utf-8')
    scenarios = re.findall(r'^([A-J]) · ([a-z_]+) \|', system, re.M)
    if ([s for s, _ in scenarios] != list('ABCDEFGHIJ') or
            any(name not in cases or not name.startswith(s.lower()+'_') for s, name in scenarios)):
        raise ValueError('A through J must reference captured tests')
    if 'FAILED' in rust or 'failed' in browser or not cases:
        raise ValueError('Unexpected regression log')
    for key,(result,dependencies,module,tests,seen,gap) in trace.items():
        if (module,tests,seen,gap) != tuple(status[key][1:]):
            raise ValueError(f'Different evidence for {key}')
        for dep in re.findall(r'\b[A-Z]+-\d\d\b',dependencies):
            if dep not in identifiers or dep == key:
                raise ValueError(f'Invalid dependency {dep} for {key}')
        if result == 'COMPLETE_VERIFIED':
            if key in gates or gap!='—' or status[key][0]!='tested':
                raise ValueError(f'Contradictory gate for {key}')
            for name in tests.split(', '):
                if name not in cases:
                    raise ValueError(f'No captured passing result for {key} and {name}')
        elif gates.get(key) != trace[key] or gap=='—':
            raise ValueError(f'Missing release gate {key}')
    if gates.keys()-trace.keys():
        raise ValueError('Unknown release blocker')
    print(f'{len(trace)} identifiers, 40 acceptance cases, {len(gates)} open rows. All verified citations matched the captured run.')


if __name__ == '__main__':
    check()
