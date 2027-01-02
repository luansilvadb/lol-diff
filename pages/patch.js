// The patch of the published game data, from the file the app itself follows, beside this page. On any
// failure the line stays empty: nothing else on the page depends on it.
fetch('v10/index.json', { cache: 'no-cache' })
  .then((response) => (response.ok ? response.json() : Promise.reject(new Error(response.statusText))))
  .then(({ patch, publishedAt }) => {
    const date = new Date(typeof publishedAt === 'string' ? publishedAt : '');
    if (typeof patch !== 'string' || !patch || Number.isNaN(date.getTime())) return;
    // As text, never as markup.
    document.getElementById('patch').textContent =
      `Dados do jogo no patch ${patch}, publicados em ${date.toLocaleDateString('pt-BR')}.`;
  })
  .catch(() => {});
