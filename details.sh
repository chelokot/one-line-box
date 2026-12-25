S=$1; bash compare.sh $S $2; for q in "k1 orig 420x420+20+400" "k2 rep 420x420+20+400" "k3 orig 420x420+640+80" "k4 rep 420x420+640+80" "k5 orig 420x420+480+560" "k6 rep 420x420+480+560"; do set -- $q; magick $S/$2.png -crop $3 +repage -resize 800x800 $S/$1.png; done
magick \( $S/k1.png $S/k2.png +append \) \( $S/k3.png $S/k4.png +append \) \( $S/k5.png $S/k6.png +append \) -append $S/k.png
