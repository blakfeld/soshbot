#!/bin/bash

# Quick script to check and validate your Instagram redirect URI

echo "Instagram OAuth Redirect URI Checker"
echo "===================================="
echo ""

# Check if .env file exists
if [ -f ".env" ]; then
    REDIRECT_URI=$(grep "^INSTAGRAM_REDIRECT_URI=" .env | cut -d'=' -f2- | tr -d '"' | tr -d "'")
    if [ -n "$REDIRECT_URI" ]; then
        echo "✓ Found INSTAGRAM_REDIRECT_URI in .env:"
        echo "  $REDIRECT_URI"
        echo ""
        
        # Validate format
        if [[ $REDIRECT_URI == https://* ]]; then
            echo "✓ Uses HTTPS (required for Instagram OAuth)"
        else
            echo "✗ WARNING: Does not use HTTPS - Instagram OAuth requires HTTPS"
        fi
        
        if [[ $REDIRECT_URI == */admin/channels/instagram/oauth/callback ]]; then
            echo "✓ Has correct callback path"
        else
            echo "✗ WARNING: Missing or incorrect callback path"
            echo "  Expected: .../admin/channels/instagram/oauth/callback"
        fi
        
        if [[ $REDIRECT_URI == */ ]]; then
            echo "✗ WARNING: Has trailing slash - remove it!"
        else
            echo "✓ No trailing slash"
        fi
        
        # Check for port
        if [[ $REDIRECT_URI == https://localhost:* ]]; then
            PORT=$(echo $REDIRECT_URI | sed -n 's/.*:\([0-9]*\).*/\1/p')
            if [ "$PORT" = "443" ]; then
                echo "⚠ Note: Port 443 is default for HTTPS - you can omit it:"
                echo "  Use: https://localhost/admin/channels/instagram/oauth/callback"
            fi
        fi
        
        echo ""
        echo "Next steps:"
        echo "1. Go to https://developers.facebook.com/apps"
        echo "2. Select your app"
        echo "3. Go to: Instagram > API setup with Instagram login > Set up Instagram business login"
        echo "4. Scroll to 'OAuth redirect URIs'"
        echo "5. Make sure this EXACT URI is listed:"
        echo "   $REDIRECT_URI"
        echo ""
        echo "The URI in Meta Dashboard must match EXACTLY (case-sensitive, no trailing slash)"
    else
        echo "✗ INSTAGRAM_REDIRECT_URI not found in .env file"
    fi
else
    echo "✗ .env file not found"
fi



