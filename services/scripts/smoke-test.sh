#!/usr/bin/env bash
# Checks every running test service: GET /health over TLS 1.3 with the test CA succeeds and
# names the right service; a client limited to TLS 1.2 is rejected (spec A-16, TA-46).
# Usage: services/scripts/smoke-test.sh [host]   (default host: localhost; ports from compose)
set -euo pipefail
host="${1:-localhost}"
ca="$(cd "$(dirname "$0")/.." && pwd)/certs/ca.crt"
declare -A ports=([demo-issuer]=8443 [demo-verifier]=8444 [demo-rp]=8445 [alarm-relay]=8446)
status=0
for service in demo-issuer demo-verifier demo-rp alarm-relay; do
  url="https://${host}:${ports[$service]}/health"
  body=""
  for _ in $(seq 1 30); do
    body="$(curl -fsS --tlsv1.3 --cacert "$ca" "$url" 2>/dev/null)" && break
    sleep 1
  done
  if [[ "$body" == *"\"service\":\"$service\""* && "$body" == *'"status":"ok"'* ]]; then
    echo "ok   $service: $body"
  else
    echo "FAIL $service: no healthy answer from $url" >&2
    status=1
  fi
  if curl -fsS --tlsv1.2 --tls-max 1.2 --cacert "$ca" "$url" >/dev/null 2>&1; then
    echo "FAIL $service accepts TLS 1.2" >&2
    status=1
  else
    echo "ok   $service rejects TLS 1.2"
  fi
done
exit "$status"
