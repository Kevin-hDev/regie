/** Tauri pose cette marque avant tout script de la page. */
export const dansFenetre = (): boolean => '__TAURI_INTERNALS__' in globalThis;
