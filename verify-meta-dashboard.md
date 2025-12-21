# Verify Instagram OAuth Redirect URI in Meta Dashboard

## Current Redirect URI
Based on your logs, your app is using:
```
https://soshbot.dev/admin/channels/instagram/oauth/callback
```

## Steps to Verify in Meta Dashboard

1. **Go to Meta App Dashboard**
   - Visit: https://developers.facebook.com/apps
   - Select your app (App ID: 1875523156380700)

2. **Navigate to Instagram Settings**
   - Click on **Instagram** in the left sidebar
   - Go to: **API setup with Instagram login**
   - Click: **Set up Instagram business login**

3. **Check OAuth Redirect URIs in Instagram Settings**
   - Scroll down to the **OAuth redirect URIs** section
   - Look for the list of allowed redirect URIs

4. **ALSO Check Facebook OAuth Settings** (may be required)
   - Go back to the main app dashboard
   - Click on **Settings** in the left sidebar
   - Click on **Basic**
   - Scroll down to **Valid OAuth Redirect URIs**
   - Ensure your redirect URI is also listed here

5. **Verify the Exact Match**
   The redirect URI in the dashboard must match EXACTLY:
   ```
   https://soshbot.dev/admin/channels/instagram/oauth/callback
   ```
   
   **Common issues:**
   - ❌ `https://soshbot.dev/admin/channels/instagram/oauth/callback/` (trailing slash)
   - ❌ `https://www.soshbot.dev/...` (www prefix)
   - ❌ `http://soshbot.dev/...` (http instead of https)
   - ❌ `https://soshbot.dev/...` (missing /admin path)
   - ✅ `https://soshbot.dev/admin/channels/instagram/oauth/callback` (correct)

6. **Add if Missing**
   - If the URI is not in either list, add it to BOTH:
     - Instagram settings: Click **Add URI** and enter the redirect URI
     - Facebook settings: Click **Add URI** and enter the redirect URI
   - Enter: `https://soshbot.dev/admin/channels/instagram/oauth/callback`
   - Click **Save Changes** in both locations
   - Wait 2-5 minutes for changes to propagate

7. **Test Again**
   - Restart your server
   - Try the OAuth flow again

## Debugging Tips

If it still doesn't work:

1. **Check server logs** - Look for the exact redirect URI being used (it will be logged when you initiate OAuth)
2. **Copy-paste the URI** - Don't type it manually, copy from logs
3. **Check for typos** - Even one character difference will fail
4. **Configure in BOTH places** - Make sure the redirect URI is in:
   - Instagram > API setup with Instagram login > OAuth redirect URIs
   - Facebook > Settings > Basic > Valid OAuth Redirect URIs
5. **Wait for propagation** - Meta changes can take 2-5 minutes
6. **Try in incognito** - Clear cookies/cache
7. **Check for trailing slashes** - The URI must NOT end with a `/`

## Alternative: Check via API

You can also verify your app settings programmatically, but the dashboard is the easiest way.



