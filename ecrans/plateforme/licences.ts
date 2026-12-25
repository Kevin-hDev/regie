// `licences.txt`, écrit à la construction à côté des écrans : un fichier de l'appli, pas une réponse du moteur. Vide : illisible.
export const lireLicences = (): Promise<string> =>
	fetch('licences.txt').then((reponse) => (reponse.ok ? reponse.text() : '')).catch(() => '');
