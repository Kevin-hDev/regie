// Ce qui attend un geste, une ligne par chose. Rien à signaler : rien ne s'affiche.
import { ChevronRight, FileWarning, FolderX, Inbox, MessageSquare } from 'lucide-react';
import { lien } from '../../coquille/route.ts';
import { compter } from '../../donnees/comptes.ts';
import type { Demarrage } from '../../plateforme/contrat/Demarrage.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import * as T from '../../textes/accueil.ts';
import { fr } from '../../textes/francais.ts';

export function ARegarder({ demarrage: { atelier, illisibles, conflits }, videos }: { demarrage: Demarrage; videos: VideoVue[] }) {
	const { aTrier, retours } = compter(videos);
	const absents = atelier?.sources.filter(({ presente }) => !presente).map(({ nom }) => nom) ?? [];
	const lignes = [
		aTrier > 0 && { vers: 'videos/a-trier', icone: Inbox, texte: T.aTrier(aTrier) },
		retours > 0 && { vers: 'retours', icone: MessageSquare, texte: T.retours(videos.reduce((total, { retours_ouverts }) => total + retours_ouverts, 0), retours) },
		absents.length > 0 && { vers: 'reglages', icone: FolderX, texte: T.dossiersAbsents(absents) },
		illisibles.length + conflits.length > 0 && { vers: 'reglages', icone: FileWarning, texte: T.fichesDeCote(illisibles.length, conflits.length) },
	].filter((ligne) => ligne !== false);
	if (lignes.length === 0) return null;
	return (
		<ul className="a-regarder">
			{lignes.map(({ vers, icone: Icone, texte }) => (
				<li key={texte}><a href={lien(vers)}><Icone className="icone petite" aria-hidden /><span>{fr(texte)}</span><ChevronRight className="icone petite" aria-hidden /></a></li>
			))}
		</ul>
	);
}
