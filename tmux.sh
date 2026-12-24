#!/bin/sh
set -eu

cd "$(dirname "$0")"
session=finance-awesome
thread=${CODEX_THREAD_ID:-}
case "$thread" in *[!a-fA-F0-9-]*) echo 'Identificador de sesión inválido' >&2; exit 1;; esac

if ! tmux has-session -t "=$session" 2>/dev/null; then
    main=$(tmux new-session -d -s "$session" -n codex -c "$PWD" -P -F '#{pane_id}')
    server=$(tmux split-window -v -d -l 30% -t "$main" -c "$PWD" -P -F '#{pane_id}')
    editor=$(tmux new-window -d -t "$session:" -n nvim -c "$PWD" -P -F '#{pane_id}')
    tmux send-keys -t "$main" "codex resume ${thread:---last}" Enter
    tmux send-keys -t "$server" 'sh scripts/web-dev.sh' Enter
    tmux send-keys -t "$editor" 'nvim .' Enter
fi

if [ -n "${TMUX:-}" ]; then
    exec tmux switch-client -t "=$session"
fi
exec tmux attach-session -t "=$session"
