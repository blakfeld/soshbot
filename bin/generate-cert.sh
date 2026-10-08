#!/bin/bash

# Script to generate self-signed SSL certificate for local development
# This is required for Instagram OAuth which requires HTTPS

set -eu

CERT_DIR="certs"
CERT_FILE="$CERT_DIR/localhost.crt"
KEY_FILE="$CERT_DIR/localhost.key"

echo "Generating self-signed SSL certificate for local development..."

# Create certs directory if it doesn't exist
mkdir -p "$CERT_DIR"

# Generate private key and certificate
openssl req -x509 -newkey rsa:4096 -nodes \
    -keyout "$KEY_FILE" \
    -out "$CERT_FILE" \
    -days 365 \
    -subj "/CN=localhost" \
    -addext "subjectAltName=DNS:localhost,DNS:*.localhost,DNS:*.soshbot.dev,DNS:soshbot.dev,IP:127.0.0.1,IP:::1"

echo ""
echo "✓ Certificate generated successfully!"
echo ""
echo "Certificate: $CERT_FILE"
echo "Private Key: $KEY_FILE"
echo ""
echo "To use these certificates, set the following environment variables:"
echo "  export TLS_CERT_PATH=$CERT_FILE"
echo "  export TLS_KEY_PATH=$KEY_FILE"
echo ""
echo "Or add them to your .env file:"
echo "  TLS_CERT_PATH=$CERT_FILE"
echo "  TLS_KEY_PATH=$KEY_FILE"
echo ""
echo "Note: You'll need to accept the self-signed certificate in your browser."
echo "For production, use certificates from a trusted CA (e.g., Let's Encrypt)."
echo ""

