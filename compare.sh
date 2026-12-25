S=$1; I=$2
node replica.js $S/rep.png
magick $I -crop 514x514+87.6+216.4 +repage -filter Lanczos -resize 1080x1080! -colorspace Gray $S/orig.png
magick $S/orig.png $S/rep.png +append $S/cmp.png
