/** `lieu` est à l'intérieur de `dossier`, sur Mac comme sous Windows. */
export const dedans = (lieu: string | null, dossier: string): boolean => lieu !== null && lieu.startsWith(dossier) && /^[/\\]/.test(lieu.slice(dossier.length));
