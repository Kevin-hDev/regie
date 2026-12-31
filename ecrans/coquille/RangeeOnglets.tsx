// La rangée d'onglets, en haut de la fenêtre. Une liste de boutons : un `role="tab"` n'a pas le droit de contenir sa croix.
import { Plus, X } from 'lucide-react';
import { useLayoutEffect, useRef, type KeyboardEvent, type WheelEvent } from 'react';
import { flushSync } from 'react-dom';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Infobulle } from '../composants/Infobulle.tsx';
import { Rondeau } from '../composants/Progres.tsx';
import { exportEnCours } from '../donnees/relecture.ts';
import { useLecture } from '../donnees/useLecture.ts';
import { GENRES, avancee, partDe, travailEnCours } from '../textes/coquille.ts';
import { fr } from '../textes/francais.ts';
import { NOUVEL_ONGLET, ONGLETS, fermerOnglet } from '../textes/onglets.ts';
import { avecCommande } from '../textes/raccourcis.ts';
import { nommer } from './nomOnglet.ts';
import { choisirOnglet, useOnglets } from './onglets.ts';
import { idVideo, lireRoute, surUneVideo } from './route.ts';
import { changerDeRang, useDeplacerOnglet } from './useDeplacerOnglet.ts';
import { useGestesOnglets } from './useGestesOnglets.ts';
import './onglets.css';

/** Une souris sans molette de côté fait défiler la rangée avec la sienne. */
const surMolette = ({ currentTarget, deltaX, deltaY }: WheelEvent) => { if (deltaX === 0) currentTarget.scrollLeft += deltaY; };

export function RangeeOnglets() {
	const { onglets, choisi } = useOnglets();
	const { ouvrir, fermer } = useGestesOnglets();
	const videos = useLecture({ type: 'videos' }).donnees;
	const travaux = useLecture({ type: 'travaux' }).donnees;
	const atelier = useLecture({ type: 'demarrage' }).donnees?.atelier;
	const liste = useRef<HTMLUListElement>(null);
	const { enCours, prendreOnglet, styleDe } = useDeplacerOnglet(liste, onglets);
	const boutonChoisi = () => liste.current!.querySelector<HTMLElement>('[aria-current]');
	useLayoutEffect(() => { boutonChoisi()?.scrollIntoView({ block: 'nearest', inline: 'nearest' }); }, [choisi, onglets.length]);
	const fermerIci = (id: string) => { flushSync(() => fermer!(id)); boutonChoisi()?.focus(); };
	const surTouche = (evenement: KeyboardEvent, id: string, rang: number) => {
		const { key, altKey, currentTarget } = evenement;
		if (fermer !== null && (key === 'Delete' || key === 'Backspace')) fermerIci(id);
		const sens = altKey ? Number(key === 'ArrowRight') - Number(key === 'ArrowLeft') : 0;
		if (sens === 0) return;
		// Sinon le navigateur revient à la page d'avant.
		evenement.preventDefault();
		if (onglets[rang + sens] !== undefined) changerDeRang(currentTarget.closest('li')!, id, rang + sens);
	};
	return (
		<nav className="onglets-fenetre" aria-label={ONGLETS} data-tauri-drag-region="deep">
			<ul ref={liste} onWheel={surMolette} data-tirage={enCours || undefined}>
				{onglets.map((onglet, rang) => {
					const { nom, icone: Icone, dossier } = nommer(onglet, videos, atelier);
					const ouvert = onglet.id === choisi;
					const { chemin } = lireRoute(onglet.adresse);
					const sortie = surUneVideo(chemin) ? exportEnCours(travaux, idVideo(chemin)) : undefined;
					const avance = sortie && travailEnCours(GENRES.export, partDe(sortie.etat));
					return (
						<li key={onglet.id} style={styleDe(rang)}>
							<Infobulle texte={[nom, dossier, avance].filter(Boolean).join(' · ')} siCoupe>
								<button type="button" aria-current={ouvert ? 'page' : undefined} onClick={() => choisirOnglet(onglet.id)} onPointerDown={(evenement) => prendreOnglet(evenement, onglet.id)} onKeyDown={(evenement) => surTouche(evenement, onglet.id, rang)}>
									{sortie ? <Rondeau part={partDe(sortie.etat)} /> : <Icone className="icone petite" aria-hidden />}<span className="coupe">{fr(nom)}</span>
									{sortie ? <> <span className="lu-seulement">{fr(avance!)}</span>{sortie.etat.type === 'en_cours' && <span className="part" aria-hidden>{fr(avancee(sortie.etat))}</span>}</> : dossier !== null && <> <span className="coupe dossier">{dossier}</span></>}
								</button>
							</Infobulle>
							{fermer !== null && <BoutonIcone icone={X} nom={fermerOnglet(nom)} touche={ouvert ? avecCommande('W') : undefined} onClick={() => fermerIci(onglet.id)} />}
						</li>
					);
				})}
			</ul>
			<BoutonIcone icone={Plus} nom={NOUVEL_ONGLET} touche={avecCommande('T')} onClick={() => ouvrir()} />
		</nav>
	);
}
