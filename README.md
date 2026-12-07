# Rust Full Stack Starter

A production-ready full-stack starter template built with Rust and modern web technologies. It provides a structured foundation for building scalable web applications with a REST API, database integration, authentication, observability, and deployment support.

## Tech Stack

### Backend
- **Rust** – Systems programming language
- **Axum** – HTTP web framework
- **Tokio** – Asynchronous runtime
- **Tower** – Middleware and service abstractions
- **SQLx** – Asynchronous SQL toolkit
- **SQLite** – Database
- **Serde** – Serialization and deserialization

### Frontend
- **React** – UI library
- **TypeScript** – Type-safe JavaScript
- **Vite** – Frontend build tool
- **Tailwind CSS** – Utility-first CSS framework

### DevOps & Tooling
- Docker
- GitHub Actions
- Structured logging and observability

## Project Structure

```text
rust-fullstack-starter/
├── api/                # Rust backend application
├── app/                # React frontend application
├── docs/               # Project documentation
├── .github/            # GitHub Actions workflows
└── README.md
```

## TODO

### Backend

- [x] Set up the Rust API using Axum, Tokio and Tower.
- [x] Implement the health-check endpoint.
- [ ] Implement application configuration and shared application state.
- [ ] Integrate SQLite with SQLx.
- [ ] Set up database migrations.
- [ ] Implement RESTful CRUD endpoints.
- [ ] Add request validation and centralized error handling.
- [ ] Implement authentication and authorization.
- [ ] Add structured logging and observability.
- [ ] Write unit and integration tests.

### Frontend

- [ ] Set up the React application using Vite and TypeScript.
- [ ] Configure Tailwind CSS.
- [ ] Integrate the frontend with the REST API.
- [ ] Implement authentication and application routing.
- [ ] Add API state management.

### DevOps & Deployment

- [ ] Add Docker support.
- [ ] Configure CI/CD with GitHub Actions.
- [ ] Document production deployment.

## Development Status

🚧 **Under active development.**

This project is being developed incrementally, with an emphasis on clean architecture, maintainability, performance and practical production-ready conventions.