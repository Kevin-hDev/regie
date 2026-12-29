/** Le contenu d'un média, à partir de l'adresse que rend `Plateforme.media`. La même lecture dans la fenêtre et au banc. */
export async function lireOctets(adresse: string, arret?: AbortSignal): Promise<ArrayBuffer> {
	const reponse = await fetch(adresse, { signal: arret });
	if (!reponse.ok) throw new Error(`Média introuvable (${reponse.status})`);
	return reponse.arrayBuffer();
}

/** Un morceau d'un média. Sans `Content-Range`, il passerait pour le fichier entier : 2 images lues sur 240, et aucune erreur. */
export async function lireMorceau(adresse: string | URL | Request, demande?: RequestInit): Promise<Response> {
	const reponse = await fetch(adresse, demande);
	if (reponse.status === 206 && reponse.headers.has('Content-Range')) return reponse;
	await reponse.body?.cancel();
	throw new Error(`Média illisible (${reponse.status})`);
}

/** Rend le statut. Sans type de contenu : avec, la page demanderait d'abord à la fenêtre la permission d'envoyer. */
export async function envoyerOctets(adresse: string, octets: Uint8Array<ArrayBuffer> | null): Promise<number> {
	const reponse = await fetch(adresse, { method: 'POST', body: octets });
	await reponse.body?.cancel();
	return reponse.status;
}
