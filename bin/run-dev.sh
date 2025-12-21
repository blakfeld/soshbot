#!/bin/bash

set -euo pipefail

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
PROJECT_DIR=$(dirname "$SCRIPT_DIR")

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Check if certificates exist
if [ ! -f "${PROJECT_DIR}/certs/localhost.crt" ] || [ ! -f "${PROJECT_DIR}/certs/localhost.key" ]; then
    echo -e "${YELLOW}Warning: SSL certificates not found. Generating them...${NC}"
    "$SCRIPT_DIR/generate-cert.sh"
fi

# Check if nginx config exists
if [ ! -f "${PROJECT_DIR}/nginx.conf" ]; then
    echo -e "${RED}Error: "${PROJECT_DIR}/nginx.conf" not found${NC}"
    exit 1
fi

# Function to cleanup on exit
cleanup() {
    echo -e "\n${YELLOW}Shutting down services...${NC}"
    # Kill nginx if we started it
    if [ -n "$NGINX_PID" ]; then
        kill $NGINX_PID 2>/dev/null || true
    fi
    # Kill cargo/rust server
    pkill -P $$ 2>/dev/null || true
    exit 0
}

trap cleanup SIGINT SIGTERM

# Start nginx if not already running
if ! pgrep -x nginx > /dev/null; then
    echo -e "${GREEN}Starting nginx...${NC}"
    # Test nginx config first
    if ! sudo nginx -t -c "$(PROJECT_DIR)/nginx.conf" 2>/dev/null; then
        echo -e "${YELLOW}Note: Could not test nginx config with sudo. Attempting to start anyway...${NC}"
    fi
    
    # Try to start nginx (may need sudo)
    sudo nginx -c "$(PROJECT_DIR)/nginx.conf" 2>/dev/null || {
        echo -e "${YELLOW}Note: Could not start nginx with sudo. You may need to start it manually:${NC}"
        echo -e "${YELLOW}  sudo nginx -c $(pwd)/nginx.conf${NC}"
        echo -e "${YELLOW}Continuing with server only...${NC}"
    }
else
    echo -e "${GREEN}Nginx is already running${NC}"
fi

# Start the Rust server (cargo run will be called by bacon, so we just wait)
echo -e "${GREEN}Starting Rust server...${NC}"
echo -e "${GREEN}Server will be available at: https://localhost${NC}"
echo -e "${YELLOW}Press Ctrl+C to stop both services${NC}"

# Wait for interrupt
wait

