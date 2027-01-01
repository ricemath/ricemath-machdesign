step_root="$PWD"
tool_bin="$step_root/target/language-gate-tools/bin"
mkdir -p "$tool_bin"
for name in bash dirname readlink; do
    ln -sf "$(command -v "$name")" "$tool_bin/$name"
done

red=0
for pair in 'kotlin/gate.sh kotlinc' 'php/gate.sh php' 'swift/gate.sh swift' 'vb/gate.sh dotnet'; do
    set -- $pair
    script="$step_root/$1"
    tool="$2"
    output="$tool_bin/$tool.out"
    set +e
    PATH="$tool_bin" bash "$script" >"$output" 2>&1
    status=$?
    set -e
    if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
        echo "language gate missing-tool check failed: $script (status $status)" >&2
        red=1
    fi
done
if grep -nE 'S[K]IPPED' "$step_root/kotlin/gate.sh" "$step_root/php/gate.sh" "$step_root/swift/gate.sh" "$step_root/vb/gate.sh"; then
    echo "language gate still contains skipped-check text" >&2
    red=1
fi
if [ "$red" -ne 0 ]; then
    exit 1
fi
echo "Language gate tools: all four missing-tool checks passed"
