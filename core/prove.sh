#!/bin/bash
# Proves the core with Rattle and builds build/one-line-core from the proof. Without a complete proof there is no program.
#
# RATTLE is the compiler, built from https://github.com/anthropics/rattle.
# RATTLE_ROOT is where Bazel built Rattle's logic: `bazel info output_base`.
# RATTLE_LIBRARY is a folder with the interfaces, contracts and theorems of the library: std.rti, std.rtc, std.contracts, std.theorem and so on.
set -e
here=$(cd "$(dirname "$0")" && pwd)
out=$here/../build/proof
mkdir -p "$out"
library="core os access global heap alloc std"
bin=execroot/_main/bazel-out/k8-fastbuild/bin/external/rattle+/bazel
threads="--threads ${THREADS:-8}"
interfaces=$(for name in $library; do echo --interface $RATTLE_LIBRARY/$name.rti --codegen-interface $RATTLE_LIBRARY/$name.rtc; done)
contracts=$(for name in $library; do echo --contracts $RATTLE_LIBRARY/$name.contracts; done)
theorems=$(for name in $library; do echo $RATTLE_LIBRARY/$name.theorem; done)
folder() { [ -d "$here/$2" ] && find "$here/$2" -name '*.antt' -printf "$1 %P=%p "; true; }
logic="$(cat "$here/logic.args") --logic-hashes $bin/logic.hashes --checked-logic $bin/checked_logic"
linux="$(cat "$here/logic.args") --logic RattleLinuxHost=external/rattle+/logic/linux/host/src --logic-hashes $bin/linux_logic.hashes --checked-logic $bin/checked_linux_logic"

cd "$RATTLE_ROOT"
$RATTLE interface "$here/src/main.rs" --crate-name line $threads $interfaces --codegen-output "$out/line.rtc" --output "$out/line.rti"
$RATTLE contracts --crate-name line $threads $logic $interfaces $contracts $(folder --antt specs) --untracked "$here/src/main.rs" --output "$out/line.contracts"
$RATTLE theorem --crate-name line $threads $logic $interfaces $contracts $(folder --spec specs) $(folder --antt proofs) --untracked "$here/src/main.rs" --output "$out/line.theorem"
$RATTLE verdict --crate-name line $threads $linux -O3 $theorems "$out/line.theorem" --output "$out/one-line-core"
cp "$out/one-line-core" "$here/../build/one-line-core"
