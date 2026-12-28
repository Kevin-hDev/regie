// Ce qui attend un geste, une ligne par chose. Rien à signaler : rien ne s'affiche.
import { CalendarClock, ChevronRight, DatabaseBackup, FileWarning, FolderX, History, Inbox, MessageSquare } from 'lucide-react';
import { lien } from '../../coquille/route.ts';
import { compter } from '../../donnees/comptes.ts';
import type { Demarrage } from '../../plateforme/contrat/Demarrage.ts';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import * as T from '../../textes/accueil.ts';
import { licencesARenouveler } from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { RATEE, retourIa } from '../../textes/sauvegardes.ts';
import { aRenouveler } from '../bibliotheque/filtres.ts';
import { CHEMINS, RAYONS } from '../bibliotheque/rayons.ts';

export function ARegarder({ demarrage: { atelier, illisibles, conflits, sauvegarde_ratee, retour_ia }, videos, elements }: { demarrage: Demarrage; videos: VideoVue[]; elements: ElementVu[] }) {
	const { aTrier, retours, aRetoucher } = compter(videos, atelier?.fiche.listes ?? []);
	const absents = atelier?.sources.filter(({ presente }) => !presente).map(({ nom }) => nom) ?? [];
	const presses = elements.filter(aRenouveler);
	const lignes = [
		aTrier > 0 && { vers: 'videos/a-trier', icone: Inbox, texte: T.aTrier(aTrier) },
		retours > 0 && { vers: 'retours', icone: MessageSquare, texte: T.retours(retours, aRetoucher) },
		absents.length > 0 && { vers: 'reglages/dossiers', icone: FolderX, texte: T.dossiersAbsents(absents) },
		illisibles.length + conflits.length > 0 && { vers: 'reglages/dossiers', icone: FileWarning, texte: T.fichesDeCote(illisibles.length, conflits.length) },
		sauvegarde_ratee !== null && { vers: 'reglages/dossiers', icone: DatabaseBackup, texte: RATEE },
		retour_ia !== null && { vers: 'reglages/dossiers', icone: History, texte: retourIa(retour_ia) },
		...RAYONS.map((rayon) => {
			const nombre = presses.filter((element) => element.rayon === rayon).length;
			return nombre > 0 && { vers: `${CHEMINS[rayon]}?renouveler=oui`, icone: CalendarClock, texte: licencesARenouveler(rayon, nombre) };
		}),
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
