from check_secrets import PRIVATE, SECRET

for path in ['data/archivo', 'datos.db-wal', 'tmp/.env.local', 'copia.xlsx', 'privado.bundle']:
    assert PRIVATE.search(path)
for value in [b'ghp_' + b'x' * 36, b'SQLite format 3\0', b'password="' + b'a' * 20 + b'"']:
    assert SECRET.search(value)
assert not PRIVATE.search('.env.example')
assert not SECRET.search(b'const password = field.value')
