# Cola de mensajes, exportación y estimación de contexto

## Historia de usuario

Como usuario de IChatty, quiero encolar mensajes mientras el modelo responde, exportar conversaciones y observar una estimación del contexto usado para poder continuar trabajando sin interrumpir el flujo y conservar mis conversaciones.

## Alcance

- Mantener el botón **Stop** como acción explícita e independiente.
- Enviar mensajes nuevos a una cola FIFO mientras una solicitud o investigación está en curso.
- Procesar cada mensaje en orden, con su respuesta antes del siguiente mensaje.
- Permitir cancelar la respuesta activa; los mensajes en cola siguen procesándose.
- Exportar mensajes visibles y fuentes a Markdown o JSON, omitiendo reasoning y datos internos.
- Mostrar por conversación un porcentaje aproximado basado en caracteres visibles contra la referencia de 12.000 caracteres. No presentarlo como tokens ni como límite real del modelo.

## Criterios de aceptación

- Dado que una respuesta está activa, cuando el usuario envía nuevos mensajes, estos aparecen en la cola y la respuesta actual continúa sin interrupción.
- Dado que hay varios mensajes en cola, cuando termina cada turno, se procesa exactamente el siguiente mensaje en orden FIFO.
- Dado que el usuario detiene la respuesta activa, cuando esta se cancela, los mensajes pendientes permanecen en cola y continúan uno por uno.
- Dado que el usuario cambia o crea una conversación mientras hay una solicitud o cola activa, la operación se bloquea para no cruzar mensajes entre conversaciones.
- Dado que una conversación tiene mensajes, cuando se exporta, Markdown y JSON contienen los mensajes visibles y fuentes permitidas, sin reasoning, tool context ni otros campos internos.
- Dado que cambia el contenido visible del chat, el indicador aproximado se actualiza y se limita a 100%.

## Verificación

- `node --check static/app.js`
- `git diff --check`
- `cargo fmt --check`, `cargo clippy --all-targets --all-features`, `cargo test`
- Smoke manual: enviar dos mensajes durante una generación, verificar orden y respuestas; detener la respuesta activa con mensajes en cola; probar cada formato de exportación; verificar que reasoning/contexto interno no se exporten.
