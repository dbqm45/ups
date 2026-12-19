#!/usr/bin/env bash
# Creates a local test CA and one TLS server certificate per service in services/certs/.
# Test environment only: the CA key stays on this machine and is never committed.
# Usage: services/scripts/gen-certs.sh   (idempotent: keeps an existing CA)
set -euo pipefail
dir="$(cd "$(dirname "$0")/.." && pwd)/certs"
mkdir -p "$dir"
cd "$dir"

if [ ! -f ca.key ]; then
  openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
    -keyout ca.key -out ca.crt -days 825 -subj "/CN=UPS test CA" \
    -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign" 2>/dev/null
fi

for service in demo-issuer demo-verifier demo-rp alarm-relay; do
  openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
    -keyout "$service.key" -out "$service.csr" -subj "/CN=$service.ups.test" 2>/dev/null
  openssl x509 -req -in "$service.csr" -CA ca.crt -CAkey ca.key -CAcreateserial \
    -out "$service.crt" -days 397 \
    -extfile <(printf '%s\n' \
      "basicConstraints=critical,CA:FALSE" \
      "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" \
      "subjectAltName=DNS:$service.ups.test,DNS:$service,DNS:localhost,IP:127.0.0.1") 2>/dev/null
  rm "$service.csr"
  # Readable by the unprivileged user in the service containers; test keys only.
  chmod 644 "$service.key"
done
echo "certificates in $dir (CA: ca.crt)"
