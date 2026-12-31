step "Assistant: descriptions, examples and word search of docs/assistant/"
assistant_target="${CARGO_TARGET_DIR:-target}"
CARGO_TARGET_DIR="$assistant_target" PYTHONPATH=python python3 tools/check_assistant.py pyrmathmachdesign --self-test
CARGO_TARGET_DIR="$assistant_target" PYTHONPATH=python python3 tools/check_assistant.py pyrmathmachdesign
