# Entropia Universe Analyzer

A comprehensive data analysis tool for Entropia Universe built with Pure Rust, eGUI, and NEON DB. This application provides powerful tools for analyzing chat logs, mining sessions, item tracking, and community wiki functionality.

## Features

### Core Functionality
- **Chat Log Analysis**: Upload and analyze chat.log files for mining mentions, trading activity, and communication patterns
- **Real-time Monitoring**: Desktop helper app for continuous monitoring of chat logs, OCR window capture, and account items
- **Mining Analysis**: Track mining sessions, calculate profit/loss, analyze resource patterns and location performance
- **Item Tracking**: Monitor inventory changes from account pages, chat logs, and OCR data
- **Community Wiki**: Wiki-like interface for sharing and discovering community knowledge
- **Society System**: Private societies with controlled data sharing to community

### Technical Features
- **Pure Rust Backend**: High-performance server with async/await
- **NEON DB Integration**: PostgreSQL database with connection pooling
- **Modern Web Frontend**: Responsive design with Tailwind CSS and Alpine.js
- **Real-time Updates**: WebSocket support for live data updates
- **File Monitoring**: Automatic chat.log file watching
- **OCR Integration**: Screen capture and text recognition for Entropia window
- **RESTful API**: Clean API design for all functionality

## Prerequisites

- Rust 1.70+ (with async/await support)
- PostgreSQL database (NEON DB provided)
- Tesseract OCR (for window monitoring)
- Git

## Installation

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd entropia-analyzer
   ```

2. **Install Rust dependencies**
   ```bash
   cargo build
   ```

3. **Install Tesseract OCR**
   
   **Ubuntu/Debian:**
   ```bash
   sudo apt-get install tesseract-ocr
   ```
   
   **Windows:**
   Download from [GitHub releases](https://github.com/UB-Mannheim/tesseract/wiki)
   
   **macOS:**
   ```bash
   brew install tesseract
   ```

4. **Configure environment**
   ```bash
   cp .env.example .env
   # Edit .env with your configuration
   ```

5. **Run database migrations**
   ```bash
   cargo run --bin migrate
   ```

6. **Start the application**
   ```bash
   cargo run
   ```

## Configuration

The application uses environment variables for configuration. Key settings:

- `DATABASE_URL`: PostgreSQL connection string
- `WEB_HOST`: Web server host (default: 0.0.0.0)
- `WEB_PORT`: Web server port (default: 3000)
- `JWT_SECRET`: Secret key for JWT tokens
- `LOG_FILE_PATH`: Path to Entropia chat.log file
- `ENTROPIA_WINDOW_TITLE`: Window title for OCR monitoring

## Usage

### Web Interface

1. **Access the web interface** at `http://localhost:3000`
2. **Upload chat logs** through the Chat Analysis section
3. **Configure monitoring** in the Settings section
4. **View mining data** and analysis in the Mining section
5. **Browse items** and track inventory changes
6. **Explore community wiki** for shared knowledge

### Desktop Helper App

The desktop helper app runs automatically and handles:
- Real-time chat.log monitoring
- OCR window capture and analysis
- Account items page monitoring
- Background data processing

### API Endpoints

- `POST /api/players` - Create new player
- `POST /api/players/:id/chat-logs` - Upload chat log
- `GET /api/players/:id/chat-analysis` - Get chat analysis
- `GET /api/players/:id/mining-analysis` - Get mining analysis
- `POST /api/players/:id/monitoring` - Update monitoring settings
- `GET /api/items` - Get items by category
- `GET /api/wiki` - Get wiki pages
- `POST /api/wiki` - Create wiki page

## Database Schema

The application uses the following main tables:
- `players` - User accounts and settings
- `societies` - Society groups and permissions
- `chat_logs` - Parsed chat log entries
- `items` - Item definitions and metadata
- `player_items` - Player inventory tracking
- `mining_sessions` - Mining session data
- `mining_claims` - Individual mining claims
- `monitoring_settings` - Player monitoring preferences

## Development

### Project Structure

```
src/
├── main.rs              # Application entry point
├── config.rs            # Configuration management
├── database.rs          # Database models and operations
├── web.rs               # Web server and API routes
├── desktop.rs           # Desktop helper app
├── monitoring.rs        # Real-time monitoring
├── analysis.rs          # Data analysis algorithms
├── models.rs            # Data models and DTOs
└── utils.rs             # Utility functions

migrations/              # Database migration files
templates/               # HTML templates
static/                  # Static web assets
```

### Adding New Features

1. **Database changes**: Add migration files in `migrations/`
2. **API endpoints**: Add routes in `src/web.rs`
3. **Analysis algorithms**: Extend `src/analysis.rs`
4. **Monitoring**: Add new monitors in `src/monitoring.rs`
5. **Frontend**: Update templates and add JavaScript functionality

### Testing

```bash
# Run tests
cargo test

# Run with logging
RUST_LOG=debug cargo test

# Run specific test
cargo test test_name
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Support

For support and questions:
- Create an issue on GitHub
- Join the community Discord
- Check the wiki documentation

## Acknowledgments

- Entropia Universe community for inspiration
- Rust ecosystem for excellent libraries
- NEON for database hosting
- All contributors and testers

## Roadmap

- [ ] Mobile app for monitoring
- [ ] Advanced OCR with ML models
- [ ] Real-time notifications
- [ ] Data export functionality
- [ ] Plugin system for custom analysis
- [ ] Integration with external tools
- [ ] Advanced charting and visualization
- [ ] Multi-language support