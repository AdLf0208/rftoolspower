#!/usr/bin/env bash
# Gate probe (slice 18): does the rftoolsbase package load as a second --dev-mod/content
# package in the rftoolspower two-mod game at pin 11cd443, registering
# rftoolsbase:machine_frame (present) and NOT rftoolsbase:infused_diamond (absent)?
set -Eeuo pipefail
export LC_ALL=C
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolspower
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
TMP=${E2E_TMP:-/tmp/opencode}
SOCK=$TMP/rftoolspower-probe.sock
PARENT=$CLONE/ports/rftoolsbase/rftoolsbase.hmod
[ -n "$CTL" ] && [ -x "$CTL" ] || { echo "set CTL= to the horizon-ctl of this pin" >&2; exit 1; }
[ -n "$GAME" ] && [ -x "$GAME" ] || { echo "set GAME= to a game built with this package" >&2; exit 1; }
[ -f "$PARENT" ] || { echo "missing parent package: $PARENT" >&2; exit 1; }
SCRATCH=$(mktemp -d "$TMP/rftoolspower-probe-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$SCRATCH/game" "$SCRATCH/launcher" "$SCRATCH/data" "$SCRATCH/config"
rm -f "$SOCK"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" 2>/dev/null || true
    echo "EXIT:$status"
}
trap cleanup EXIT
# The parent .hmod as shipped carries [native] at the retired pin 0a875da, whose SDK assets
# answer 404, so the game refuses it as a dev-mod (probe-local.log: "Unknown item
# 'rftoolsbase:machine_frame'"). Load its CONTENT half instead: unpack a copy in scratch and
# strip the [native] table from the copy's manifest (the tree is never edited). The recipe
# centre is a plain data item, so only its content registration is needed here.
CONTENT_HMOD=$SCRATCH/rftoolsbase-content.hmod
python3 - "$PARENT" "$CONTENT_HMOD" <<'PY'
import re, sys, zipfile
src, dst = sys.argv[1], sys.argv[2]
zin = zipfile.ZipFile(src)
man = zin.read("horizon-mod.toml").decode()
man = re.sub(r"(?ms)^\[native\].*?(?=^\[|\Z)", "", man)
assert not re.search(r"(?m)^\[native\]", man)
with zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as zout:
    zout.writestr("horizon-mod.toml", man)
    for n in zin.namelist():
        if n.startswith(("assets/", "data/")):
            zout.writestr(n, zin.read(n))
print("content .hmod built: manifest [native] stripped, assets/+data/ only")
PY
echo "PROBE launching $GAME with --dev-mod $CONTENT_HMOD (content copy of rftoolsbase.hmod)"
cd "$SCRATCH"
"$CTL" --socket "$SOCK" launch --game "$GAME" --world ProbeDimcell --seed 20261105 --creative --offscreen \
    --wait --game-dir "$SCRATCH/game" --resources "$RES" --dev-mod "$CONTENT_HMOD" >/dev/null
ctl wait-ready 180
ctl wait 40
ctl command "clear @s" >/dev/null
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl wait 10 >/dev/null
FRAME=$(ctl inventory | jq '[.hotbar[], .main[] | select(.item == "rftoolsbase:machine_frame") | .count] | add // 0')
echo "machine_frame in inventory after give: $FRAME"
ctl command "give @s rftoolsbase:infused_diamond 1" >/dev/null 2>&1 || true
ctl wait 10 >/dev/null
INF=$(ctl inventory | jq '[.hotbar[], .main[] | select(.item == "rftoolsbase:infused_diamond") | .count] | add // 0')
echo "infused_diamond in inventory after give: $INF"
[ "$FRAME" = 1 ] || { echo "FAIL: rftoolsbase:machine_frame did not register via --dev-mod" >&2; ctl logs --lines 40 >&2 || true; exit 1; }
[ "$INF" = 0 ] || { echo "FAIL: rftoolsbase:infused_diamond unexpectedly present" >&2; exit 1; }
echo "PROBE PASS: machine_frame present via second --dev-mod package; infused_diamond absent"
