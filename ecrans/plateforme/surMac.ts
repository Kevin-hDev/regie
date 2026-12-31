// La touche et les mots changent d'un système à l'autre. Sans navigateur, comme dans un essai, ce n'est pas un Mac.
export const SUR_MAC = /Mac/.test(globalThis.navigator?.userAgent ?? '');

/** ⌘ est tenue, ou Ctrl hors d'un Mac. */
export const commandeTenue = ({ metaKey, ctrlKey }: { metaKey: boolean; ctrlKey: boolean }, surMac = SUR_MAC): boolean => (surMac ? metaKey && !ctrlKey : ctrlKey && !metaKey);
