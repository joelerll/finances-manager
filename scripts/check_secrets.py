"""Check the Git index, and optionally all reachable history, without printing matches."""
import re
import subprocess
import sys
from functools import lru_cache

PRIVATE = re.compile(
    r'(^|/)(data|\.aws|\.ssh|\.local-git|\.codex|\.agents|node_modules|target)/'
    r'|(^|/)(\.env(?!\.example$)(\..*)?|\.npmrc|resumen\.html|id_rsa|id_ed25519)$'
    r'|\.(sqlite3?|db)(-.*)?$|\.(xlsx?|xlsm|csv|tsv|bundle|pem|key|pfx|p12|bak|dump|finanzas|zip|tar\.gz)$', re.I)
SECRET = re.compile(
    rb'-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----|(?:AKIA|ASIA)[A-Z0-9]{16}'
    rb'|gh[pousr]_[\w]{30,}|github_pat_[\w]{30,}|sk-[\w-]{24,}|AIza[\w-]{35}'
    rb'|xox[baprs]-[\w-]{16,}|://[^/\s:@]+:[^/\s@]+@'
    rb'|(?i:(?:password|api_key|secret|access_token)\s*[:=]\s*["\x27][^"\x27\n]{10,}["\x27])'
    rb'|thread=[0-9a-fA-F-]{36}|eyJ[\w-]{10,}\.eyJ[\w-]{10,}\.[\w-]{12,}'
    rb'|SQLite format 3\x00|^PK\x03\x04|^FINANZAS1|/home/[\w.-]+/|/Users/[\w.-]+/')


def git(*args):
    return subprocess.check_output(['git', *args])


@lru_cache(None)
def flagged(oid):
    return bool(SECRET.search(git('cat-file', 'blob', oid)))


def check(entries):
    failed = False
    for entry in entries.split(b'\0'):
        if not entry:
            continue
        info, path = entry.split(b'\t', 1)
        mode, kind, stage = info.split()
        oid = stage if kind == b'blob' else kind
        if not mode.startswith(b'100') or PRIVATE.search(path.decode(errors='replace')) or flagged(oid):
            print(f'Revisar archivo privado, enlace o posible secreto en {path!r}', file=sys.stderr)
            failed = True
    return failed


if __name__ == '__main__':
    failed = check(git('ls-files', '-sz'))
    if sys.argv[1:] == ['--history']:
        if git('rev-parse', '--is-shallow-repository').strip() != b'false':
            sys.exit('Se necesita el historial completo.')
        for commit in git('rev-list', '--all', 'HEAD').splitlines():
            if SECRET.search(git('show', '-s', '--format=%B', commit)):
                print('Revisar mensaje del commit', commit[:10].decode(), file=sys.stderr)
                failed = True
            failed |= check(git('ls-tree', '-rz', commit))
    elif sys.argv[1:]:
        sys.exit('Uso: check_secrets.py [--history]')
    sys.exit(failed)
