---
name: regenerate-api
description: Regenerate the frontend API client (frontend/src/api/Api.ts) from the backend's OpenAPI spec. Use after adding, removing or changing backend endpoints or their request/response types, or when the user asks to regenerate, update or sync Api.ts or the API client.
---

# Regenerate the API client

`frontend/src/api/Api.ts` is generated from the running backend's OpenAPI spec. Apart from restoring `baseUrl` in step 2, never edit it by hand.

1. Check that the backend is serving the spec:

   ```sh
   curl -sf -o /dev/null http://localhost:3000/api-docs/openapi.json && echo up || echo down
   ```

   If it is down, start it with `cargo run` from `backend/` in the background and wait until the check passes. If it fails to start, show the error and stop.

   If it was already up, it may be running an older build. When backend code has changed since it started, ask the user to restart it. Don't stop a process you didn't start.

2. Regenerate the client, which overwrites `Api.ts` in place:

   ```sh
   cd "$(git rev-parse --show-toplevel)/frontend" && pnpm generate-api &&
     sed -i 's|public baseUrl: string = "";|public baseUrl: string = "http://localhost:3000";|' src/api/Api.ts &&
     grep -n 'public baseUrl' src/api/Api.ts
   ```

   The spec has no server URL, so the generator leaves `baseUrl` empty and requests would go to the Vite dev server. The `sed` restores it. Check that the last line of output shows `http://localhost:3000`.

3. Review the result with `git diff -- src/api/Api.ts` from `frontend/`. If an expected endpoint is missing, check that its handler has a `#[utoipa::path]` attribute and is registered in `backend/src/api/notes.rs`, then restart the backend and regenerate.

4. If methods or types were renamed, removed or changed, find their uses in `frontend/src` and tell the user what needs updating. Only change those files if asked.

5. If you started the backend, stop it.

Report which endpoints and types changed, or say that nothing did.
