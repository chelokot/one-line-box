rsync -a --delete --exclude out --exclude .git ./ server:Documents/Projects/one-line-box/
ssh server "cd ~/Documents/Projects/one-line-box && podman exec -w \$PWD dev bash -lc 'machine run -- timeout 110 node $*'"
