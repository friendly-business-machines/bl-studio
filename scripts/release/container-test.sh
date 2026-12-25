#!/usr/bin/env bash
# Run with Docker or Podman. The image must already be built.
set -euo pipefail
engine=${ENGINE:-docker}
image=${1:?image}
name=bl-studio-test-$$
volume=$name-data
cleanup() {
    "$engine" rm -f "$name" >/dev/null 2>&1 || true
    "$engine" volume rm "$volume" >/dev/null
}
"$engine" volume create "$volume" >/dev/null
trap cleanup EXIT
for attempt in 1 2; do
    "$engine" run --name "$name" -d -e BL_STUDIO_ORIGIN=https://studio.example \
        -v "$volume:/var/lib/bl-studio" "$image" >/dev/null
    "$engine" exec "$name" sh -ec '
        test "$(id -u)" != 0
        curl -fsS --retry 5 --retry-connrefused http://127.0.0.1:8080/healthz
        curl -fsS -H "Host: studio.example" -H "Origin: https://studio.example" \
            -H "X-BL-User: tester" -H "X-BL-Studio: 1" -H "Content-Type: application/json" \
            -d "{\"action\":{\"Open\":\"\"},\"workspace\":\"\"}" http://127.0.0.1:8080/git >/dev/null
        cd users/tester/projects/order-service
        git rev-parse HEAD
        if test "$1" = 1; then
            echo "// persisted" >>processes/approval.bl
        else
            grep -q persisted processes/approval.bl
        fi
    ' sh "$attempt"
    "$engine" stop -t 10 "$name" >/dev/null
    test "$("$engine" inspect -f '{{.State.ExitCode}}' "$name")" = 0
    "$engine" rm "$name" >/dev/null
done
