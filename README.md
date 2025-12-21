# Soshbot - Multi-Channel Social Media Scheduler

Soshbot is a social media management tool that allows you to schedule and publish posts across multiple platforms from a single interface.

## Features

- **Multi-Platform Support**: Post to Instagram, Facebook, X (Twitter), Threads, Mastodon, and Bluesky
- **Scheduled Posting**: Schedule posts for specific times or add them to a queue
- **Templates**: Create reusable post templates with placeholders
- **Platform-Specific Captions**: Different captions for different platforms in templates
- **Character Count Validation**: Real-time character counting with platform-specific limits
- **Media Upload**: Upload images and videos to accompany your posts
- **Thread Support**: Automatically split long X posts into connected tweet threads
- **Rich Text Formatting**: Automatic parsing of mentions, links, and hashtags for Bluesky

## Supported Platforms

| Platform | Character Limit | Special Features |
|----------|----------------|------------------|
| Instagram | 2,200 | Business accounts only |
| Facebook | 63,206 | Page posting |
| X (Twitter) | 280 | Thread support for long posts |
| Threads | 500 | Meta platform integration |
| Mastodon | Varies | Visibility settings, content warnings |
| Bluesky | 300 graphemes | Rich text facets (mentions, links, hashtags) |

## Quick Start

### Prerequisites

- Rust (latest stable version)
- SQLite
- OAuth apps configured for each platform you want to use

### Installation

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd soshbot
   ```

2. Set up environment variables:
   ```bash
   cp .env.example .env
   # Edit .env with your OAuth credentials
   ```

3. Run migrations:
   ```bash
   cargo run --bin server
   # Migrations run automatically on startup
   ```

4. Start the server:
   ```bash
   cargo run --bin server
   ```

5. Access the application:
   - Open `http://localhost:3000` in your browser
   - Register a new account or use the test account (see TESTING.md)

## Configuration

### Environment Variables

Required for OAuth flows:

```env
# Instagram/Facebook/Threads (Meta)
INSTAGRAM_APP_ID=
INSTAGRAM_APP_SECRET=
INSTAGRAM_REDIRECT_URI=

# X (Twitter)
X_CLIENT_ID=
X_CLIENT_SECRET=
X_REDIRECT_URI=

# Database
DATABASE_URL=sqlite:./soshbot.db

# Storage (optional - defaults to local filesystem)
STORAGE_BACKEND=local  # or "s3"
AWS_ACCESS_KEY_ID=  # if using S3
AWS_SECRET_ACCESS_KEY=  # if using S3
AWS_REGION=  # if using S3
S3_BUCKET_NAME=  # if using S3
```

### Setting Up OAuth Apps

#### Instagram/Facebook/Threads (Meta)

1. Go to [Meta for Developers](https://developers.facebook.com/)
2. Create a new app
3. Add Instagram Basic Display and/or Facebook Login products
4. Configure OAuth redirect URIs
5. Add credentials to `.env`

#### X (Twitter)

1. Go to [Twitter Developer Portal](https://developer.twitter.com/)
2. Create a new app
3. Enable OAuth 2.0
4. Set callback URL
5. Add credentials to `.env`

#### Mastodon

Mastodon uses instance-specific OAuth. No app-level configuration needed - users provide their instance URL during channel setup.

#### Bluesky

Bluesky uses app passwords, not OAuth. Users generate app passwords in their Bluesky settings and provide them during channel setup.

## Usage

See [MULTI_CHANNEL_GUIDE.md](./MULTI_CHANNEL_GUIDE.md) for detailed usage instructions.

### Basic Workflow

1. **Connect Channels**: Set up OAuth connections for each platform
2. **Create Posts**: Write captions, upload media, select channels
3. **Schedule**: Choose to publish now, later, or add to queue
4. **Monitor**: View published posts and retry failed posts

### Templates

1. **Create Template**: Save reusable post formats with placeholders
2. **Platform-Specific Captions**: Set different captions for different platforms
3. **Apply Template**: Use templates to quickly create posts

## Development

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test suite
cargo test --lib services::x::tests
cargo test --lib services::bluesky::tests
```

### Project Structure

```
src/
├── bin/
│   └── server.rs          # Main server entry point
├── db.rs                  # Database connection and pool
├── http/                  # HTTP handlers and routes
│   ├── ui/               # Web UI handlers
│   └── auth.rs           # Authentication
├── services/             # Platform-specific services
│   ├── instagram/
│   ├── facebook/
│   ├── x/
│   ├── threads/
│   ├── mastodon/
│   └── bluesky/
├── store/                # Database operations
├── use_cases/            # Business logic
└── types.rs              # Core types and enums
```

## Architecture

- **Service Pattern**: Each platform has its own service implementing the `ChannelService` trait
- **Scheduler**: Background service polls for due posts and dispatches to platform services
- **Multi-Channel Posts**: Posts can be published to multiple channels simultaneously
- **Channel-Specific Data**: JSON field stores platform-specific settings per post/channel

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## License

[Add your license here]

## Support

For issues or questions:
- Check [MULTI_CHANNEL_GUIDE.md](./MULTI_CHANNEL_GUIDE.md) for usage help
- Check [TESTING.md](./TESTING.md) for testing information
- Open an issue in the repository

