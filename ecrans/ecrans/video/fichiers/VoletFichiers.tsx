// Les fichiers du dossier : lequel se regarde, à quoi sert chacun, et comment l'emporter ailleurs.
import { Check, Ellipsis, FileText, Film, Image, Music, File, type LucideIcon } from 'lucide-react';
import type { DragEvent } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { Bandeau, Message } from '../../../composants/Zone.tsx';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import { SUR_MAC } from '../../../plateforme/surMac.ts';
import type { FichierVu } from '../../../plateforme/contrat/FichierVu.ts';
import type { Genre } from '../../../plateforme/contrat/Genre.ts';
import type { Role } from '../../../plateforme/contrat/Role.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { fr } from '../../../textes/francais.ts';
import { jourHeure, poids } from '../../../textes/temps.ts';
import * as T from '../../../textes/video.ts';
import { ENVOYER } from '../../../textes/envoi.ts';
import { OUVRIR_BOITE } from '../../../textes/outils.ts';
import { aller, lien } from '../../../coquille/route.ts';
import { virgules } from '../../../langue/ponctuation.ts';
import { useEnvoyer } from '../../envoi/useEnvoyer.ts';
import { ajouterAuxOutils } from '../../outils/liste.ts';
import { seRegarde } from '../regarde.ts';

const ICONES: Record<Genre, LucideIcon> = { video: Film, son: Music, image: Image, texte: FileText, autre: File };
const ROLES_POSSIBLES: Record<Genre, Role[]> = { video: ['finale'], son: ['finale'], image: ['couverture'], texte: ['script', 'legende'], autre: [] };

export function VoletFichiers({ detail: { fiche, fichiers, tronque }, regarde }: { detail: VideoDetail; regarde: string | null }) {
	const plateforme = usePlateforme();
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation(fiche.id);
	const dire = useAvis();
	const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const video = fiche.id;
	const envoyer = useEnvoyer();
	const versLaBoite = (chemin: string) => { ajouterAuxOutils([{ type: 'video', video, chemin }], dire); aller(lien('outils')); };
	const designer = (role: Role, chemin: string | null) => agir({ type: 'designer', video, role, chemin }).then((fait) => direAvecAnnuler(role === 'regarder' ? T.CHOIX_NOTE : T.ROLE_CHANGE, fait), signaler);
	// Le système prend le geste en main : la page ne déplace rien elle-même. Un fichier à la fois.
	const glisser = (evenement: DragEvent, chemin: string) => { evenement.preventDefault(); plateforme.glisser([{ type: 'video', video, chemin }]).catch(signaler); };
	const choisi = fiche.pieces.regarder?.choisi === true;
	// Une vidéo faite d'un seul fichier n'a rien d'autre à reconnaître.
	const sources = useLecture({ type: 'demarrage' }).donnees?.atelier?.sources;
	const unDossier = fiche.dossier !== '' && sources?.find(({ id }) => id === fiche.source)?.decoupe === 'dossier';
	const sections = (fichier: FichierVu) => [
		{ entrees: [
			{ cle: 'montrer', texte: T.montrerDans(SUR_MAC), faire: () => void plateforme.montrer({ type: 'video', video, chemin: fichier.chemin }).catch(signaler) },
			{ cle: 'envoyer', texte: ENVOYER, faire: () => envoyer([{ type: 'video', video, chemin: fichier.chemin }]) },
			// La boîte à outils ne prend que ces trois genres.
			...(['video', 'son', 'image'].includes(fichier.genre) ? [{ cle: 'boite', texte: OUVRIR_BOITE, faire: () => versLaBoite(fichier.chemin) }] : []),
		] },
		{ titre: T.ROLES_TITRE, entrees: ROLES_POSSIBLES[fichier.genre].map((role) => {
			const tenu = fiche.pieces[role]?.chemin === fichier.chemin || fichier.role === role;
			return { cle: role, texte: T.ROLES[role], coche: tenu, faire: () => void designer(role, tenu ? null : fichier.chemin) };
		}) },
	].filter(({ entrees }) => entrees.length > 0);

	if (fichiers.length === 0) return <Message texte={T.AUCUN_FICHIER} />;
	return (
		<div className="volet-fichiers">
			{tronque && <Bandeau texte={T.TROP_DE_FICHIERS} />}
			{choisi && <p className="choix-fait"><span className="discret">{fr(T.CHOIX_FAIT)}</span>{unDossier && <Bouton genre="lien" onClick={() => void designer('regarder', null)}>{T.LAISSER_CHOISIR}</Bouton>}</p>}
			<ul aria-label={T.LISTE_FICHIERS}>
				{fichiers.map((fichier) => {
					const Icone = ICONES[fichier.genre];
					return (
						<li key={fichier.chemin} draggable onDragStart={(evenement) => glisser(evenement, fichier.chemin)}>
							<Icone className="icone" aria-hidden />
							<div>
								<p className="nom-fichier">{fichier.nom}</p>
								<p className="discret petit">{fr(virgules([fichier.role && T.ROLES[fichier.role], poids(fichier.octets), jourHeure(fichier.modifie_le)]))}</p>
								{fichier.chemin === regarde
									? <p className="discret petit regarde"><Check className="icone petite" aria-hidden />{T.FICHIER_REGARDE}</p>
									: seRegarde(fichier) && <Bouton genre="lien" onClick={() => void designer('regarder', fichier.chemin)}>{T.REGARDER}</Bouton>}
							</div>
							<Menu nom={T.actionsSur(fichier.nom)} icone={Ellipsis} sections={sections(fichier)} />
						</li>
					);
				})}
			</ul>
		</div>
	);
}
