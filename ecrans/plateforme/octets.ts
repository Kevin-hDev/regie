/** Le contenu d'un média, à partir de l'adresse que rend `Plateforme.media`. La même lecture dans la fenêtre et au banc. */
export async function lireOctets(adresse: string, arret?: AbortSignal): Promise<ArrayBuffer> {
	const reponse = await fetch(adresse, { signal: arret });
	if (!reponse.ok) throw new Error(`Média introuvable (${reponse.status})`);
	return reponse.arrayBuffer();
}
