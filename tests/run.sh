#!/usr/bin/env bash

shell=$(realpath "${1:?usage: $0 /path/to/shell}")

msh() {
    printf '%s\n' "$1" | "$shell" 2>/dev/null
}

test_cd() {
    mkdir dir
    echo secret > dir/file
    [[ $(msh 'cd dir; cat file') == "secret" ]]
}

test_cd_missing_directory_fails() {
    [[ $(msh 'cd missing; echo $?') == "1" ]]
}

test_cd_in_substitution_stays_local() {
    [[ $(msh 'echo $(cd /; pwd); pwd') == "$(printf '%s\n' / "$PWD")" ]]
}

test_ls() {
    mkdir dir
    touch dir/a dir/b dir/.hidden
    [[ $(msh 'ls dir') == $'a\nb' ]]
}

test_pwd() {
    mkdir dir
    [[ $(msh 'cd dir; pwd; cd ..; pwd') == "$(printf '%s\n' "$PWD/dir" "$PWD")" ]]
}

test_alias() {
    [[ $(msh 'alias a=echo; alias b="a hello"; b world') == "hello world" ]]
}

test_alias_print() {
    [[ $(msh 'alias a=echo; alias a') == "alias a='echo'" ]]
}

test_pipe() {
    [[ $(msh 'printf "a\nb\n" | cat | tr a-z A-Z') == $'A\nB' ]]
}

test_redirect_stdout() {
    msh 'echo out > file'
    [[ $(cat file) == "out" ]]
}

test_redirect_stderr() {
    msh 'ls missing 2> file'
    grep -q missing file
}

test_expand_home() {
    [[ $(msh 'echo ~') == "$HOME" ]]
}

test_expand_dot() {
    [[ $(msh 'echo .') == "$PWD" ]]
}

test_expand_wildcard() {
    touch x.md y.md
    [[ $(msh "echo *.md '*.md'") == "x.md y.md *.md" ]]
}

test_variables() {
    [[ $(msh 'A=1; B=$(echo $A two); echo "[$B]"') == "[1 two]" ]]
}

test_variable_in_pipe() {
    [[ $(msh 'x=1 | cat; echo "[$x]"') == "[]" ]]
}

test_braced_variable() {
    [[ $(msh 'X=hi; echo ${X}x') == "hix" ]]
}

test_multiline() {
    [[ $(msh $'echo "a\nb" |\ntr a-z A-Z') == $'A\nB' ]]
}

test_command_not_found() {
    [[ $(printf 'nosuch\n' | "$shell" 2>&1) == "msh: nosuch: command not found" ]]
}

test_chain() {
    [[ $(msh 'false && echo no; false || echo yes') == "yes" ]]
}

test_exit_status() {
    msh 'exit 1'
    [[ $? == 1 ]]
}

test_background() {
    [[ $(msh "sh -c 'sleep 1; echo late' & echo early; wait") == $'early\nlate' ]]
}

test_background_chain() {
    [[ $(msh 'sleep 1 && echo late & echo early; wait') == $'early\nlate' ]]
}

failed=0
for test in $(compgen -A function test_); do
    if (cd "$(mktemp -d)" && $test); then
        echo "PASS $test"
    else
        echo "FAIL $test"
        failed=$((failed + 1))
    fi
done
echo "$failed failed"
[[ $failed == 0 ]]
