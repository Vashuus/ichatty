# Tests de aislamiento entre chats

## Historia de usuario

Como mantenedor de IChatty, quiero pruebas automáticas que verifiquen el aislamiento entre conversaciones para evitar que respuestas, registros o cambios de una conversación afecten a otra.

## Alcance

- Cubrir el rechazo de `conversation_id` desconocidos en `/api/chat` sin usar la conversación activa como fallback.
- Verificar que los streams de chats distintos se serializan mediante `model_lock` y conservan su respuesta y logs en la conversación correcta.
- Verificar que cancelar o descartar el stream de un chat libera el bloqueo para que otro chat pueda continuar.
- Cubrir el aislamiento básico del historial y de las operaciones de `Storage` (lectura, actualización y borrado por conversación).
- Usar un servidor OpenAI-compatible simulado dentro de los tests; no requiere un modelo local real ni toca `storage.json`.

## Criterios de aceptación

- Dado un `conversation_id` inexistente, cuando se solicita `/api/chat`, entonces responde `400 Unknown conversation_id` y no registra ni envía la petición al modelo.
- Dados dos chats con streams concurrentes, cuando ambos terminan, entonces el modelo solo atiende una petición a la vez y cada respuesta queda en su propio chat.
- Dado un stream activo en el chat A, cuando se cancela y llega una petición del chat B, entonces B adquiere el `model_lock` y responde sin recibir contenido de A.
- Dados dos chats guardados, cuando se lee o actualiza uno, entonces el otro conserva su título, mensajes y estado; al borrar el activo, el siguiente chat existente pasa a ser activo.
- `cargo test` ejecuta las nuevas pruebas en verde.

## Verificación

- `cargo test`
- `cargo clippy --all-targets --all-features`
- `node --check static/app.js`
- `git diff --check`
- `cargo fmt --check` (puede fallar por formato heredado en `src/tools.rs`; el código nuevo debe estar formateado)
