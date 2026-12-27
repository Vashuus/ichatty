const TOOL_LABELS = {
  web: 'Web search', web_search: 'Web search',
  gh: 'GitHub', github: 'GitHub', github_search: 'GitHub search',
  wiki: 'Wikipedia', wikipedia: 'Wikipedia',
  arxiv: 'arXiv', arxiv_search: 'arXiv search',
  docs: 'Docs', docs_search: 'Docs search',
  url: 'Web page', read_url: 'Web page',
  arbol: 'Local library', search_arbol: 'Local library',
  multi: 'Multi-source', multi_search: 'Multi-source',
  cmd: 'Command', propose_cmd: 'Command',
};

export function toolLabel(name) {
  const key = String(name || '').toLowerCase();
  return TOOL_LABELS[key] || String(name || 'Tool');
}

export function classifyTask(text) {
  const value = String(text || '');
  if (/^\/create\b/i.test(value)) return { kind: 'workspace', status: 'Preparando el workspace de este chat…' };
  if (/\b(code|coding|program|programa|programar|programación|implement|debug|function|class|código|implementar|depurar|función|archivo|crear|construir|aplicación|app|script|software)\b/i.test(value)) {
    return { kind: 'coding', status: 'Planificando los cambios de código…' };
  }
  if (/\b(search|research|investigate|sources|buscar|busca|investigar|investiga|investigación|fuentes|consulta|información|búsqueda)\b/i.test(value)) {
    return { kind: 'research', status: 'Preparando la investigación…' };
  }
  return { kind: 'general', status: 'Analizando tu solicitud…' };
}

export function localizeActivity(message, taskKind = 'general') {
  const value = String(message || '').trim();
  const rules = [
    [/^Thinking\s*\/\s*queued for the local AI/i, () => 'Esperando turno para usar la IA local…'],
    [/^Generating response/i, () => 'Preparando la respuesta…'],
    [/^Thinking\.{3}$/i, () => taskKind === 'coding' ? 'Planificando la solución de código…' : 'Analizando tu solicitud…'],
    [/^Analyzing tool results/i, () => 'Revisando los resultados de las herramientas…'],
    [/^Searching DuckDuckGo:\s*(.*)$/i, (_, query) => `Buscando en la web: ${query}`],
    [/^Searching GitHub:\s*(.*)$/i, (_, query) => `Buscando proyectos en GitHub: ${query}`],
    [/^Searching Wikipedia:\s*(.*)$/i, (_, query) => `Consultando Wikipedia: ${query}`],
    [/^Searching arXiv:\s*(.*)$/i, (_, query) => `Buscando artículos en arXiv: ${query}`],
    [/^Searching documentation:\s*(.*)$/i, (_, query) => `Buscando documentación: ${query}`],
    [/^Searching local library:\s*(.*)$/i, (_, query) => `Buscando en la biblioteca local: ${query}`],
    [/^Searching (\d+) sources in parallel:\s*(.*)$/i, (_, count, query) => `Investigando en ${count} fuentes: ${query}`],
    [/^No results, retrying with:\s*(.*)$/i, (_, query) => `Refinando la búsqueda: ${query}`],
    [/^Reading source\s+(S\d+):\s*(.*)$/i, (_, id, title) => `Leyendo fuente ${id}: ${title}`],
    [/^Reading README:\s*(.*)$/i, (_, repo) => `Leyendo el README de ${repo}…`],
    [/^Reading page:\s*(.*)$/i, (_, url) => `Leyendo la página: ${url}`],
  ];
  for (const [pattern, format] of rules) {
    const match = value.match(pattern);
    if (match) return format(...match);
  }
  return value;
}

export function toolActivity(name, status, query = '') {
  const key = String(name || '').toLowerCase();
  const labels = {
    web_search: 'Buscando en la web',
    github_search: 'Buscando en GitHub',
    wikipedia_search: 'Consultando Wikipedia',
    arxiv_search: 'Buscando artículos en arXiv',
    docs_search: 'Buscando documentación',
    read_url: 'Leyendo una página',
    search_arbol: 'Buscando en la biblioteca local',
    multi_search: 'Investigando en varias fuentes',
    workspace_list: 'Revisando los archivos del proyecto',
    workspace_read: 'Leyendo un archivo del proyecto',
    workspace_write: 'Creando o editando archivos del proyecto',
    propose_cmd: 'Preparando un comando para confirmar',
  };
  const label = labels[key] || `Ejecutando ${toolLabel(key)}`;
  if (status === 'done') {
    const completed = {
      web_search: 'Resultados web listos; analizándolos…',
      github_search: 'Resultados de GitHub listos; comparándolos…',
      wikipedia_search: 'Información de Wikipedia lista; revisándola…',
      arxiv_search: 'Artículos reunidos; revisando los resultados…',
      docs_search: 'Documentación reunida; revisando los resultados…',
      read_url: 'Página leída; analizando su contenido…',
      search_arbol: 'Resultados locales listos; revisándolos…',
      multi_search: 'Fuentes reunidas; comparando resultados…',
      workspace_list: 'Archivos del proyecto revisados.',
      workspace_read: 'Archivo leído; preparando cambios…',
      workspace_write: 'Archivos del proyecto actualizados.',
      propose_cmd: 'Comando listo para que lo revises.',
    };
    return completed[key] || 'Herramienta terminada; revisando resultados…';
  }
  const detail = String(query || '').trim().slice(0, 120);
  return detail ? `${label}: ${detail}` : `${label}…`;
}
