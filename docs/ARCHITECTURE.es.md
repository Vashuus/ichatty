# Arquitectura

Este documento describe cómo está estructurado IChatty (nombre del ejecutable: `ichatty`; directorio de datos legado: `ps4-ai`) y cómo fluyen las solicitudes por el sistema. La app funciona con cualquier servidor local de IA compatible con OpenAI y no está atada a un dispositivo o modelo específico.

## Visión general

- **Frontend**: HTML/CSS/JS estático (ES modules nativos, Atomic Design) servido por el backend Rust (`static/`). Sin build step, sin Node.
- **Backend**: un servidor local Axum (`src/`) que:
  - compone routers separados de API y frontend en el mismo origen,
  - sirve la UI embebida,
  - guarda configuración/historial localmente,
  - hace proxy del chat a un endpoint local de IA compatible con OpenAI,
  - ejecuta herramientas de investigación y produce contexto con evidencia etiquetada (`[S#]`).
- **Backend de modelo**: cualquier endpoint local compatible con OpenAI que soporte `POST /v1/chat/completions` (streaming SSE) y `GET /v1/models`.

## Módulos

### `src/main.rs`, `src/app.rs` y `src/frontend.rs`
- `main.rs` es el punto de entrada del binario; `app.rs` inicializa tracing y estado de la app, compone routers, hace bind del servidor y abre la ventana de la app.
- La API, Swagger UI y el frontend embebido comparten un único listener en loopback; las requests del frontend a la API se mantienen same-origin.
- `frontend.rs` embebe `static/` vía `rust-embed` y sirve los assets.
- `app.rs` mantiene el `AppState` compartido:
  - `client: reqwest::Client` (cliente HTTP, rustls, UA tipo navegador).
  - `model_lock: Arc<Mutex<()>>` (serializa el acceso al servidor de IA local; cola estricta).
  - `storage: Arc<Mutex<Storage>>` (config + conversaciones).
  - `logs: Arc<Mutex<Vec<Value>>>` (buffer en memoria, máx. 200).
- Al iniciar: carga storage, hace bind a `127.0.0.1:${LOCAL_AI_PORT:-3847}` (`PS4_AI_PORT` es fallback legado), imprime la URL e intenta abrir una ventana de app (Chrome/Chromium/Brave) antes de caer a `xdg-open`.

### `src/api.rs`
Router API, documentación OpenAPI/Swagger, handlers HTTP y capa de orquestación del chat.

El documento OpenAPI generado cubre la API HTTP (incluyendo schemas de request/response y tipos de media SSE). Se sirve localmente en `/api-docs/openapi.json`, con Swagger UI en `/swagger-ui`; estas rutas usan el mismo listener loopback que la app. Los assets de Swagger UI se embeben en el binario en build time y no se solicitan a un CDN en runtime.

Responsabilidades clave:
- **Config/health**: `get_config`, `set_config`, `health` (verifica `GET <api_url>/models` con timeout corto; configs antiguas con `ps4_url` siguen cargando).
- **Endpoints de tools**: wrappers finos sobre `tools::*` (`/api/tools/web|url|arbol|github|wikipedia|arxiv|docs|multi`).
- **Endpoints de comandos**: `/api/tools/cmd/plan` (devuelve un plan) y `/api/tools/cmd/exec` (requiere workspace válido de la conversación como cwd y confirmación explícita de la UI).
- **Historial**: listar/obtener/guardar/eliminar conversaciones y `new_chat`.
- **Logs**: `GET /api/logs` (en memoria). Las entradas llevan `chat_id` y se separan por chat en la UI; se eliminan cuando se elimina su chat.
- **Investigación (SSE)**: `/api/investigate` emite progreso (`status`, `results`, `source`, `source_error`, `done`, `error`).
- **Chat (SSE)**: `/api/chat` es el punto de entrada principal (ver flujo abajo).

Helpers importantes en `api.rs`:
- `build_chat_body(...)` - construye la request estilo OpenAI (`messages`, `stream`, `temperature`, `chat_template_kwargs.enable_thinking`, y opcionalmente `tools`).
- `tool_definitions()` - schemas de tools OpenAI expuestos al modelo (investigación, operaciones de archivos del workspace y planificación de comandos).
- `request_model_once(...)` - sondeo no-streaming para detectar tool calls o falta de soporte de tools.
- `execute_tool_call(...)` - despacha tool calls del modelo a `tools.rs`.
- `maybe_run_slash_tool(...)` - detecta prefijos `/web /gh /url /arbol /wiki /arxiv /docs /multi /create` y ejecuta la tool server-side antes de llamar al modelo.

### `src/tools.rs`
Todas las primitivas de investigación/comandos y el modelo de evidencia.

- **Modelo de evidencia**: `EvidenceSource { id, title, url, domain, snippet, extract, kind }`.
- **Respuesta de tool**: `ToolResponse { ok, tool, query, context, items, sources, error }`.
- **Constructor de contexto**: `build_context()` formatea un header + reglas de evidencia + bloques de fuente `[S#]`, recortado a un tamaño máximo.
- **Búsqueda web**: endpoint HTML de DuckDuckGo, normalización/dedup de URL, fetch + limpieza de páginas top, selección de extracto relevante.
- **Lectores**: `tool_url`/`fetch_and_clean` (strip HTML, `html2text`, fallback a texto plano).
- **GitHub**: búsqueda en API de GitHub (con fallback DDG) + fetch de README.
- **Wikipedia**: API MediaWiki (ES luego EN) + fetch de extracto.
- **arXiv**: query API Atom + parseo XML pequeño.
- **Docs**: búsqueda web acotada a dominios de docs comunes.
- **Multi**: ejecuta varias tools y combina fuentes (limita el total).
- **Biblioteca local**: recorre un directorio buscando `.md/.txt`, puntúa por coincidencias en nombre/ruta/contenido, devuelve snippets.
- **Workspace**: las tools del modelo listan/leen/escriben archivos solo dentro del workspace de la conversación activa. Las rutas son relativas, se rechazan escapes por symlink y se limita cada archivo a 1 MB.
- **Cmd**: `plan_cmd` (sin ejecución) y `exec_cmd` (`bash -lc`, requiere workspace, timeout 30s, stdout/stderr acotado, captura exit code). El workspace es solo el directorio de trabajo y no es un sandbox.

### `src/storage.rs`
Persistencia y modelo de datos.

- `AppConfig`: `api_url` (se acepta `ps4_url` legado), `library_path`, perfiles de sistema (`name`, `prompt`, `avatar` opcional como emoji, URL de imagen o `data:image` pequeño), `search_mode`, `multi_sources`, `reasoning_mode`.
- `Conversation` / `ChatMessage` (los mensajes pueden incluir `reasoning` y `tool_context`).
- `Storage`: carga/guarda `storage.json` bajo el dir de datos local; asegura que exista una conversación activa.
- Helpers: `expand_tilde`, `trim_to_chars` (limitación de contexto), `now_ts`.
- Límites: `MAX_CONTEXT_CHARS` (12.000 chars) usado al construir prompts/contexto de tools.

### `src-tauri/` (Tauri v2, AppImage)
- Envoltorio desktop (Tauri v2) que reutiliza el núcleo (`ichatty` lib).
- Inicia el servidor Axum local (`ichatty::app::start_server()`) y navega el webview a la URL loopback.
- Mantiene intactos los contratos `/api/*` y SSE (sin migración a IPC en esta etapa).
- Bundling Linux objetivo: **AppImage** (`cargo tauri build --bundles appimage`).
- CI: `.github/workflows/build-appimage.yml` construye/publica el AppImage en tags `v*` o manual.

### `static/` (Atomic Design, CSR, sin bundler)
- `index.html` - shell estático (markup base) que monta la app y carga el entrypoint ESM.
- `src/main.js` - bootstrap CSR.
- `src/app/` - capa de app (`store.js` estado, `api.js` cliente HTTP, `dom.js` utilidades).
- `src/components/atoms/` - piezas base (`avatar.js`, `markdown.js`, `controls.css`).
- `src/components/molecules/` - composición pequeña (`activity.js`, `markdown.css`, `reasoning.css`, `tool-cards.css`, `investigation.css`).
- `src/components/organisms/` - bloques de UI (`sidebar.css`, `chat.css`, `composer.css`, `overlays.css`).
- `src/components/templates/` - layout (`layout.css`).
- `src/components/pages/` - página (`chat-page.js`, orquestación UI/estado/SSE).
- `src/styles/` - tokens/base y `index.css` (importa CSS por capas en orden).

### Variables de entorno

| Variable | Default | Notas |
| --- | --- | --- |
| `LOCAL_AI_PORT` | `3847` | Puerto HTTP loopback para UI, API y docs API. Valores faltantes/inválidos usan `3847`; si no puede bindear, el servidor elige un puerto libre y lo imprime. |
| `PS4_AI_PORT` | — | Fallback legado, leído solo cuando `LOCAL_AI_PORT` no está seteado. |
| `RUST_LOG` | `info,tower_http=warn` | Filtro de tracing opcional. |

`.env.example` es solo referencia. El binario lee variables de entorno del proceso y no carga `.env`; no hay loader dotenv configurado.

## Flujo de request: chat (`POST /api/chat`, SSE)

1. **El cliente envía** `{ messages, think, auto_tools, conversation_id?, search_mode? }`.
2. **El servidor toma snapshot de config** (URL API local, prompt de sistema activo, modo de búsqueda) y loguea un resumen.
3. **Augmentación por slash command (server-side)**: si el último mensaje de usuario empieza con `/web|/gh|/url|/arbol|/wiki|/arxiv|/docs|/multi|/create`, el servidor ejecuta la tool y agrega un bloque `[TOOL CONTEXT]` a ese mensaje (recortado a `MAX_CONTEXT_CHARS`) e instruye al modelo a citar `[S#]`. `/create` crea una carpeta workspace para la conversación.
   - Caso especial: `/cmd <...>` devuelve una respuesta SSE con evento `tool` (plan) + un mensaje corto del asistente; **no** ejecuta el comando.
4. **Armado del prompt**: construye `messages` estilo OpenAI = prompt de sistema + últimos ~16 mensajes (recortados). El contenido se recorta por chars por seguridad.
5. **Lock del modelo**: adquiere `model_lock` para que solo una request/stream al modelo local corra a la vez. El lock se mantiene hasta que termina el stream SSE.
6. **Loop de tool-calling (opcional, sondeo no-stream)** cuando `auto_tools` es true:
   - Envía request no-streaming con `tools` y `tool_choice=auto`.
   - Los nombres de tools ofrecidos al modelo se filtran por `search_mode` configurado (ver `api.rs::allowed_tool_names`).
   - Si el modelo devuelve `tool_calls`: ejecuta cada tool, emite eventos SSE `tool`/`meta`, agrega resultados como mensajes `role:"tool"` y repite (máx. 2 rondas).
   - Si el modelo devuelve una respuesta final normal: la emite como `reasoning`/`delta`/`done` y termina.
   - Si el servidor rechaza tools / no las soporta: cae a streaming directo.
7. **Streaming final**: `POST <api_url>/chat/completions` con `stream: true`; reenvía deltas SSE del modelo como eventos `reasoning`/`delta`/`usage`/`done`. Maneja `[DONE]`.

El cliente también soporta **modo de búsqueda forzado**: cuando `search_mode` no es `auto` y el usuario no escribió un slash command, la UI puede llamar primero a `/api/investigate` y luego enviar el prompt enriquecido a `/api/chat`. El modo multi-source ejecuta fuentes configuradas en paralelo.

## Modelo de evidencia

- Cada tool de investigación devuelve `sources: EvidenceSource[]` con IDs estables (`S1..Sn`) para esa respuesta.
- `build_context()` renderiza un bloque legible para humano/modelo que contiene:
  - un header,
  - reglas de evidencia (usar solo `[S#]`, no inventar, citar, decir "Not found in reviewed sources" cuando falte),
  - URL/dominio/snippet/extracto por fuente.
- El prompt de chat instruye al modelo a citar `[S#]`. Multi-source re-numera fuentes (`S1..Sn`) en el resultado combinado.

## Eventos SSE

### Eventos de `/api/chat` (server -> client)
- `status` - fase/mensaje (queued, thinking, generating).
- `meta` - notas/warnings y a veces fuentes adjuntas.
- `tool` - progreso de tool-call (name/status/query/url) o payload de plan cmd.
- `delta` - chunk de contenido del asistente.
- `reasoning` - chunk de razonamiento/thinking (cuando el modelo lo provee).
- `tool_calls_delta` - deltas crudos de tool-call en stream (passthrough best-effort).
- `usage` - payload de uso de tokens.
- `done` - finalización (puede incluir finish reason/usage).
- `error` - mensaje de error.

### Eventos de `/api/investigate`
- `status` - fase (`search`/`reading`) + mensaje humano (+ url/id).
- `results` - lista de resultados para una fuente/kind.
- `source` - una fuente de evidencia.
- `source_error` - error de fetch/lectura por fuente.
- `done` - payload final `ToolResponse`.
- `error` - error fatal de investigación.

## Esquema de storage (alto nivel)

`storage.json` (pretty-printed) contiene:

```json
{
  "config": {
    "ps4_url": "http://192.168.1.9:8080/v1",
    "library_path": "~/Documents/AI_Library",
    "system_profile": "Precise Coding",
    "system_profiles": [{ "name": "...", "prompt": "..." }],
    "search_mode": "auto",
    "multi_sources": ["web", "wikipedia", "github", "docs"]
  },
  "conversations": [
    {
      "id": "uuid",
      "title": "...",
      "created_at": 0,
      "updated_at": 0,
      "messages": [
        { "role": "user|assistant|system|tool", "content": "...", "reasoning": "...", "tool_context": "..." }
      ]
    }
  ],
  "active_conversation_id": "uuid"
}
```

Notas:
- El servidor guarda el `Storage` completo en cambios de config/historial. La API acepta solo los mensajes provistos por el cliente para la conversación objetivo; nunca toma mensajes de otros chats, y `conversation_id` se valida contra chats guardados (sin fallback al chat activo). La UI mantiene uso de tokens por chat, cambiar de chat restaura los contadores de ese chat, y el streaming de un chat no puede renderizar en otro.
- `MAX_CONTEXT_CHARS` limita cuánto contenido de tool/usuario se inyecta en prompts.
- Los logs no se persisten. 

## Decisiones de diseño / constraints

- **Lock único de modelo**: evita sobrecargar una sola instancia del modelo local.
- **Local-first**: bindea a localhost, guarda datos localmente, sin DB externa.
- **Evidence-first**: las tools devuelven extractos/snippets y se instruye al modelo a citar `[S#]`.
- **Cmd "safe-ish"**: split plan/confirmar/ejecutar, timeout, output acotado (igual es inherentemente riesgoso).
- **Sin secretos en el repo**: la config vive en el dir de datos local del usuario. 

## Limitaciones conocidas

- Sin autenticación ni soporte multiusuario.
- El scraping HTML de DuckDuckGo y algunos extractores pueden romperse o rate-limitarse.
- La búsqueda en biblioteca local es matching simple por tokens sobre `.md/.txt` (no índice vectorial).
- El sondeo de tool-calling asume semántica OpenAI-compatible; servidores no compatibles caen a streaming. 
- El frontend está modularizado en ESM (Atomic Design) sin bundler; la lógica de página (`chat-page.js`) aún concentra gran parte de la orquestación y puede seguir partiéndose en organismos más pequeños.

El proyecto está en desarrollo activo; preferir cambios pequeños y bien probados y actualizar la documentación junto con los cambios de comportamiento.
