#!/bin/bash
# Lanza los cuatro sistemas 10 veces, con un push cada 5 minutos para que
# una medida haya terminado antes de que empiece la siguiente.
for i in $(seq 1 10); do
    git commit --allow-empty -m "Medida $i (#23)" && git push || exit 1
    [ "$i" -lt 10 ] && sleep 300
done
