out=$1; repo=$2; rm -rf $out shots_$out; mkdir -p shots_$out; shift 2
printf '%s\n' "$@" | xargs -P 8 -I{} sh -c 'timeout 100 node '$repo'/sheet.js "$PWD/shots_'$out'/v{}.png" 1 1600 "{}" >/dev/null'
.venv/bin/python normalize.py $out shots_$out/*.png | tail -3
