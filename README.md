# People of Greenwood Discord app

For integration tests recommend using docker to stand up a Postgres instance.
These are located in the `server` folder.

```shell
docker-compose up -d
```

## Application deployment

### Bastion host

### Database
Naming of migration scripts should follow the format:

`V{migration number}__{descriptive name}.sql`

Example: `V1__create_wager_table.sql`

### Serverless
The application is expected to be deployed as a Cloud Run instance with network security configured for the database.

Expected environment variables:
- DB_CONNECTION_STRING - connection string formatted for use by [SQLx Postgres driver](https://github.com/launchbadge/sqlx)
- DISCORD_PUBLIC_KEY - the public key used for Ed25519 verification of inbound calls
- DISCORD_TOKEN - Discord access token for the application
- DISCORD_APPLICATION_ID - Discord application id
