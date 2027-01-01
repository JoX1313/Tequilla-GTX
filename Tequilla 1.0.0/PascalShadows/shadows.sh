set -eu
mkdir -p "$OUT"
cp -r "$ORIGINAL"/. "$OUT"/
for p in "$SRC"/*.compute.hlsl; do
 name=$(basename "$p" .hlsl)
 "$DXC" -nologo -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D LARP_RT_MISS=1 "$p" -Fo "$OUT/$name.dxil"
 rm -f "$OUT/$name.views"
done
