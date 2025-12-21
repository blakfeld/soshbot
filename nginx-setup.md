# Nginx HTTPS Setup for Soshbot

This setup uses nginx as a reverse proxy to handle HTTPS/TLS termination, while the Rust server runs on HTTP. This is a standard production pattern.

## Quick Start

1. **Generate SSL certificate** (if you haven't already):
   ```bash
   ./generate-cert.sh
   ```

2. **Install nginx** (if not already installed):
   - macOS: `brew install nginx`
   - Ubuntu/Debian: `sudo apt-get install nginx`
   - Other: See nginx documentation

3. **Copy nginx config**:
   ```bash
   # Option 1: Use the config file directly
   sudo cp nginx.conf /usr/local/etc/nginx/servers/soshbot.conf  # macOS with Homebrew
   # OR
   sudo cp nginx.conf /etc/nginx/sites-available/soshbot.conf   # Linux
   sudo ln -s /etc/nginx/sites-available/soshbot.conf /etc/nginx/sites-enabled/
   
   # Option 2: Include it in your main nginx.conf
   # Add: include /path/to/soshbot/nginx.conf;
   ```

4. **Test nginx configuration**:
   ```bash
   sudo nginx -t
   ```

5. **Start/Reload nginx**:
   ```bash
   sudo nginx  # Start
   # OR
   sudo nginx -s reload  # Reload if already running
   ```

6. **Start your Rust server** (on HTTP, port 3000):
   ```bash
   cargo run --bin server
   ```

7. **Access your app**:
   - HTTPS: https://localhost
   - HTTP (will redirect to HTTPS): http://localhost

## Environment Variables

Make sure your `.env` file has:
```bash
INSTAGRAM_REDIRECT_URI=https://localhost/admin/channels/instagram/oauth/callback
```

Update `localhost` to your actual domain if deploying.

## Production Notes

- For production, use certificates from a trusted CA (Let's Encrypt, etc.)
- Update `server_name` in nginx.conf to your actual domain
- Consider using systemd or similar to manage both nginx and the Rust server
- The Rust server should bind to `127.0.0.1:3000` (localhost only) for security

## Troubleshooting

- Check nginx error logs: `sudo tail -f /var/log/nginx/error.log`
- Verify certificates exist: `ls -la certs/`
- Test backend connection: `curl http://127.0.0.1:3000/health`
- Check nginx is running: `sudo nginx -t && ps aux | grep nginx`

