# Deploying GISST with Containers

## Google Auth Setup

For authentication, we use Google Auth. Set it up with the following steps.

1. Create a project in the [Google Cloud console](https://console.cloud.google.com) if you don't have one already.
2. Go to [Google Auth platform clients page](https://console.cloud.google.com/auth/clients).
3. Add a new client. Select "Web Application", give it a name, and fill in the following:
  - Authorized JavaScript origins: The URL you will be hosting GISST at, ex: `https://gisst.example.com`
  - Authorized redirect URIs: The same URL as above with the path `/auth/google/callback`, ex: `https://gisst.example.com/auth/google/callback`
4. Note down the client ID and client secret. You will add them in the configuration.

## Configuration

1. Copy `example.env` -> `.env`, and `config/production.toml.example` -> `config/production.toml`. Fill both files accordingly.
  - Uncomment and fill out `POSTGRES_PASSWORD` and `MEILI_MASTER_KEY` (ex. use `openssl rand -hex 32` to generate them).
  - `meili_search_key` is filled in later on.
  - Fill in the google auth information as obtained in the above section.
2. Place certificate in `nginx/certs/fullchain.crt` and `nginx/certs/privkey.key`.
3. Bring up meilisearch container with `docker compose up -d meilisearch`.
4. Get the `meili_search_key` with `docker compose exec meilisearch curl -X GET 'http://localhost:7700/keys?limit=3' -H 'Authorization: Bearer MASTER_KEY'`. Fill in your `MASTER_KEY` you generated earlier.
5. Fill in `config/production.toml` with the `meili_search_key`.
6. Now bring up the rest of the stack with `docker compose up -d`. It should automatically build and bring up everything.

Now, you can run `init_indices`, or run `load_examples.sh` (which automatically runs `init_indices`). Commands are provided below. Make sure to fill in `MEILI_API_KEY` in the command.

**init_indices**
```bash
docker compose exec -it gisst init-indices http://gisst_meili:7700 <MEILI_API_KEY>
```

or:

**load_examples.sh**
```bash
docker compose run --rm \
  -v ./data/gisst:/app/backend/data \
  -v ./config/production.toml:/app/backend/config/production.toml:ro \
  -v ../backend/load_examples.sh:/app/backend/load_examples.sh:ro \
  -v ../backend/examples:/app/backend/examples \
  -v ../build:/app/build \
  -v .env:/app/backend/.env:ro \
  -e GISST_CONFIG_PATH="/app/backend/config" \
  -e MEILI_URL="http://gisst_meili:7700" \
  -e MEILI_API_KEY="" \
  -it gisst \
  bash -c "./load_examples.sh --no-build"
```
