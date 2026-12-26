out=$1; repo=$2; rm -rf $out shots_$out; mkdir -p shots_$out; shift 2
printf '%s\n' "$@" | xargs -P 8 -I{} sh -c 'shot="$PWD/shots_'$out'/v{}"; '$repo'/target/release/one-line-box sheet "$shot.ppm" 1 1600 "{}" && magick "$shot.ppm" "$shot.png" && rm "$shot.ppm"'
.venv/bin/python normalize.py $out shots_$out/*.png | tail -3
