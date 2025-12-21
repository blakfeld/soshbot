# Fix "Insufficient Developer Role" Error

This error occurs when the Instagram account you're trying to connect doesn't have the proper role/permissions in your Meta App.

## Quick Fix Steps

### Option 1: Add Yourself as a Developer/Administrator (Recommended)

1. **Go to Meta App Dashboard**
   - Visit: https://developers.facebook.com/apps
   - Select your app

2. **Navigate to Roles**
   - Click on **Roles** in the left sidebar
   - Click on **Roles** tab

3. **Add Yourself**
   - Click **Add People**
   - Enter your Facebook account email (the one associated with your Instagram account)
   - Select role: **Administrator** or **Developer**
   - Click **Add**

4. **Wait and Retry**
   - Wait 2-5 minutes for changes to propagate
   - Try connecting your Instagram account again

### Option 2: Add Instagram Account as Test User (If App is in Development Mode)

If your app is in **Development** mode:

1. **Go to App Settings**
   - Visit: https://developers.facebook.com/apps
   - Select your app
   - Go to **Settings** > **Basic**

2. **Check App Mode**
   - Look for "App Mode" section
   - If it says "Development", you need to add test users

3. **Add Test Users**
   - Go to **Roles** > **Roles**
   - Click on **Test Users** tab
   - Click **Add Test Users**
   - Enter the Instagram account email
   - OR go to **Roles** > **Roles** and add the account as a Developer/Tester

### Option 3: Switch App to Live Mode (If Ready)

If your app is ready for production:

1. **Go to App Review**
   - Visit: https://developers.facebook.com/apps
   - Select your app
   - Go to **App Review** in the left sidebar

2. **Request Permissions**
   - Request the Instagram permissions you need:
     - `instagram_business_basic`
     - `instagram_business_content_publish`

3. **Switch to Live Mode**
   - Once approved, go to **Settings** > **Basic**
   - Toggle "App Mode" to **Live**

## Important Notes

- **The Instagram account must be associated with the Meta App** - The account you're trying to connect must be linked to a Facebook account that has access to the app
- **Role Hierarchy**: Administrator > Developer > Tester
- **Development Mode**: Only users with roles can use the app
- **Live Mode**: Anyone can use the app (after permissions are approved)

## Still Having Issues?

1. **Verify Instagram Account Association**
   - Make sure the Instagram account is connected to a Facebook account
   - The Facebook account must have access to the Meta App

2. **Check App Status**
   - Go to **Settings** > **Basic**
   - Verify the app is not restricted or disabled

3. **Wait for Propagation**
   - Role changes can take 2-5 minutes to take effect
   - Try again after waiting

4. **Check Logs**
   - Look at your server logs for the exact error message
   - The error message will provide specific guidance

