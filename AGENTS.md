# IChatty

## Comandos
- `cargo run` inicia el servidor; `LOCAL_AI_PORT=3847 cargo run` fija el puerto (fallback legacy: `PS4_AI_PORT`). Si falta/está ocupado, usa `3847` o elige un puerto libre y muestra la URL.
- `.env.example` es solo referencia: el binario **no carga `.env`**; exporta variables en el entorno. `RUST_LOG` es opcional (default `info,tower_http=warn`).
- Verificación: `cargo fmt --check`, `cargo clippy --all-targets --all-features`, `cargo test`. Test único: `cargo test <filtro>`.
- No hay CI/workflows. Los tests son unitarios inline (`mod tests` en `src/api.rs`, `src/storage.rs`, `src/tools.rs`) y no requieren servidor AI; la prueba manual de chat sí requiere un endpoint OpenAI-compatible.

## Estructura y comportamiento
- `src/main.rs` delega en `src/app.rs` (estado compartido: cliente HTTP, `model_lock` que serializa requests al modelo, storage, logs en memoria; bind solo `127.0.0.1`; abre ventana Chrome/Chromium/Brave `--app=` y cae a `xdg-open`). Rutas API/OpenAPI en `src/api.rs`; frontend embebido en `src/frontend.rs`.
- UI estática sin bundler en `static/`, incrustada con `rust-embed`: cambiarla requiere recompilar/reiniciar. Swagger UI/OpenAPI se sirven local en `/swagger-ui` y `/api-docs/openapi.json` (assets embebidos; el primer build puede descargar el archivo upstream).
- `src/tools.rs` implementa investigación, herramientas de workspace y comandos; `src/storage.rs` define config/modelos/persistencia. Contratos y flujos: `docs/ARCHITECTURE.md` y `docs/TOOLS.md`.
- Al agregar/cambiar una herramienta, mantener nombres/contratos sincronizados en: slash command (`api.rs::maybe_run_slash_tool`), endpoint/handler y ruta, schema de tool-calling (`tool_definitions`) + dispatcher (`execute_tool_call`), y UI en `static/` (ver checklist en `docs/TOOLS.md`).
- Persistencia local en `~/.local/share/ps4-ai/storage.json` (dir legacy `ps4-ai`, vía `dirs::data_local_dir()`); workspaces por chat bajo `workspaces/<chat_id>`. No commitear datos locales. Si cambian endpoints, nombres de tools o campos de config, actualiza `README.md`/`docs/*` en el mismo cambio.

## Límites de seguridad
- Sin autenticación y solo localhost; no exponer a redes no confiables.
- `/api/tools/cmd/exec` solo corre tras confirmación explícita de la UI y requiere workspace existente de la conversación; el workspace es el cwd, **no un sandbox** (los comandos pueden tocar otros archivos locales). Las herramientas de archivos del modelo quedan restringidas al workspace del chat (rutas relativas, sin escapes por symlink, máx. 1 MB).
