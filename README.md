<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Laravel Rust CRUD

A full-stack CRUD application built with Laravel for Rust, featuring:
- Rust backend with Axum
- React frontend with Inertia.js
- SQLite database for development

## Getting Started

### Prerequisites
- Rust (latest stable)
- Node.js 18+
- SQLite

### Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/divyashrestha/laravel-rust-curd.git
   cd laravel-rust-curd
   ```

2. Copy the environment file:
   ```bash
   cp .env.example .env
   ```

3. Install Rust dependencies:
   ```bash
   cargo build
   ```

4. Install Node dependencies:
   ```bash
   npm install
   ```

5. Run database migrations:
   ```bash
   cargo run -- migrate
   ```

6. Build the frontend:
   ```bash
   npm run build
   ```

7. Start the development server:
   ```bash
   cargo run
   ```

   Or run with hot-reload:
   ```bash
   # Terminal 1 - Rust server
   cargo run
   
   # Terminal 2 - Vite dev server
   npm run dev
   ```

The application will be available at `http://localhost:8000`.

## Database Configuration

This project uses **SQLite** by default for local development. The configuration is in `.env`:
```env
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://database.sqlite
```

To use PostgreSQL instead, uncomment the PostgreSQL config and comment out SQLite:
```env
# DB_CONNECTION=sqlite
# DATABASE_URL=sqlite://database.sqlite

DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/laravel
```

## Features

- **Authentication**: User registration, login, logout
- **CRUD Operations**: Create, read, update, delete resources
- **Modern Frontend**: React + TypeScript with Inertia.js
- **Database Migrations**: Version-controlled schema changes
- **Queue Workers**: Background job processing

## Project Structure

```
├── src/              # Rust backend source
│   ├── http/         # HTTP handlers & middleware
│   ├── models/       # Database models
│   ├── routes/       # Route definitions
│   └── config/       # Configuration
├── resources/        # Frontend assets
│   ├── js/           # React components
│   ├── css/          # Styles
│   └── views/        # HTML templates
├── database/         # Migrations & seeders
├── public/           # Static assets
└── tests/            # Integration tests
```

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
