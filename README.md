# SCIM Server

A Rust implementation of a SCIM (System for Cross-domain Identity Management) REST API server. This server provides a complete implementation of the SCIM 2.0 specification for managing users and groups.

## Features

- **SCIM 2.0 Compliant**: Implements the core SCIM 2.0 specification
- **User Management**: Full CRUD operations for user resources
- **Group Management**: Full CRUD operations for group resources
- **Filtering & Pagination**: Support for SCIM filtering and pagination
- **Schema Discovery**: Automatic schema and resource type discovery
- **In-Memory Storage**: Demo implementation with in-memory storage
- **RESTful API**: Clean REST API following SCIM conventions

## API Endpoints

### Service Provider Configuration
- `GET /ServiceProviderConfig` - Get service provider configuration

### Schemas
- `GET /Schemas` - List available schemas

### Resource Types
- `GET /ResourceTypes` - List available resource types

### Users
- `POST /Users` - Create a new user
- `GET /Users` - List users (with optional filtering)
- `POST /Users/.search` - Search users (with filter in request body)
- `GET /Users/{id}` - Get user by ID
- `PUT /Users/{id}` - Update user
- `DELETE /Users/{id}` - Delete user

### Groups
- `POST /Groups` - Create a new group
- `GET /Groups` - List groups (with optional filtering)
- `POST /Groups/.search` - Search groups (with filter in request body)
- `GET /Groups/{id}` - Get group by ID
- `PUT /Groups/{id}` - Update group
- `DELETE /Groups/{id}` - Delete group

### Health Check
- `GET /health` - Health check endpoint

## Getting Started

### Prerequisites

- Rust 1.70 or later
- Cargo

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd scim-server
```

2. Build the project:
```bash
cargo build --release
```

3. Run the server:
```bash
cargo run
```

The server will start on `http://localhost:3000`.

## Usage Examples

### Create a User

```bash
curl -X POST http://localhost:3000/Users \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
    "userName": "john.doe",
    "name": {
      "givenName": "John",
      "familyName": "Doe"
    },
    "emails": [{
      "value": "john.doe@example.com",
      "primary": true
    }],
    "active": true
  }'
```

### Get a User

```bash
curl http://localhost:3000/Users/{user-id}
```

### List Users with Filtering

```bash
curl "http://localhost:3000/Users?filter=userName eq \"john.doe\""
```

### Create a Group

```bash
curl -X POST http://localhost:3000/Groups \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
    "displayName": "Developers",
    "members": [{
      "value": "user-id-here",
      "display": "John Doe"
    }]
  }'
```

### Search Users

```bash
curl -X POST http://localhost:3000/Users/.search \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:SearchRequest"],
    "filter": "active eq true",
    "startIndex": 1,
    "count": 10
  }'
```

## SCIM Features Implemented

### Core Resources
- **User**: Complete user resource with all standard attributes
- **Group**: Group resource with member management
- **Schema**: Schema discovery for User and Group resources
- **ResourceType**: Resource type discovery

### Operations
- **Create**: Create new resources
- **Read**: Retrieve resources by ID
- **Update**: Update existing resources
- **Delete**: Remove resources
- **Search**: Search and filter resources
- **List**: Paginated listing of resources

### Filtering
Basic SCIM filtering is supported:
- `userName eq "value"`
- `active eq true/false`
- `displayName co "value"`

### Pagination
- `startIndex`: Starting index (1-based)
- `count`: Number of results per page

## Architecture

The server is built using:
- **Axum**: Modern async web framework for Rust
- **Serde**: Serialization/deserialization
- **Tokio**: Async runtime
- **DashMap**: Concurrent hash map for storage
- **Chrono**: Date/time handling
- **UUID**: Unique identifier generation

## Storage

Currently implements in-memory storage for demonstration purposes. In a production environment, you would want to replace this with a persistent storage solution like:
- PostgreSQL
- MySQL
- MongoDB
- Redis

## Error Handling

The server implements proper SCIM error responses with:
- HTTP status codes
- SCIM error types
- Detailed error messages
- Proper content negotiation

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## SCIM Specification

This implementation follows the SCIM 2.0 specification as defined in:
- RFC 7643: System for Cross-domain Identity Management: Core Schema
- RFC 7644: System for Cross-domain Identity Management: Protocol

For more information about SCIM, visit: https://tools.ietf.org/html/rfc7643
