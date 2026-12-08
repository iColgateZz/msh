#!/usr/bin/env bash

shell=$(realpath "${1:?usage: $0 /path/to/shell}")
work=$(mktemp -d)
passed=0
failed=0

check() {
    local name=$1 expected=$2 actual=$3
    if [[ "$actual" == "$expected" ]]; then
        passed=$((passed + 1))
        echo "PASS $name"
    else
        failed=$((failed + 1))
        echo "FAIL $name: expected '$expected', got '$actual'"
    fi
}

run() {
    (cd "$work" && "$shell" 2>/dev/null)
}

mkdir -p "$work/dir"
echo secret > "$work/dir/file"
check cd "secret" "$(echo 'cd dir; cat file' | run)"

check cd_missing "alive 1" "$(echo 'cd missing; echo alive $?' | run)"

check cd_in_substitution "/ $work" "$(echo 'echo $(cd /; pwd); pwd' | run | xargs)"

touch "$work/dir/a" "$work/dir/.hidden"
check ls "a file" "$(echo 'ls dir' | run | tr '\n' ' ' | xargs)"

check pwd "$work/dir $work" "$(echo 'cd dir; pwd; cd ..; pwd' | run | xargs)"

check alias "hello world" "$(echo 'alias a=echo; alias b="a hello"; b world' | run)"

check alias_print "alias a='echo'" "$(echo 'alias a=echo; alias a' | run)"

check pipe "2" "$(echo 'ls dir | cat | wc -l' | run | xargs)"

echo 'echo out > out; ls missing 2> err' | run
check redirect_stdout "out" "$(cat "$work/out")"
check redirect_stderr "1" "$(grep -c missing "$work/err")"

check expand_home "$HOME" "$(echo 'echo ~' | run)"

check expand_dot "$work/dir" "$(echo 'cd dir; echo .' | run)"

touch "$work/x.md" "$work/y.md"
check expand_wildcard "x.md y.md *.md" "$(echo "echo *.md '*.md'" | run)"

check variables "[1 two]" "$(echo 'A=1; B=$(echo $A two); echo "[$B]"' | run)"

check braced_variable "hix" "$(echo 'X=hi; echo ${X}x' | run)"

check multiline "a b" "$(printf 'echo "a\nb" |\ntr "\\n" " "\n' | run | xargs)"

check chain "yes" "$(echo 'false && echo no; false || echo yes' | run)"

check exit_status "1" "$(echo 'exit 1' | run; echo $?)"

check background "early late" "$(echo "sh -c 'sleep 1; echo late' & echo early; wait" | run | xargs)"

check background_chain "early late" "$(echo 'sleep 1 && echo late & echo early; wait' | run | xargs)"

rm -rf "$work"
echo "$passed passed, $failed failed"
[[ $failed -eq 0 ]]
