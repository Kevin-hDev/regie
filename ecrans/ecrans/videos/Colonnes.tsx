// Une colonne par étape de la liste suivie, puis les publiées. On tire une carte, ou Alt + ← et →.
import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent } from 'react';
import { Liste } from '../../composants/Liste.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { useTirer } from '../../composants/useTirer.ts';
import { lirePreference, noterPreference } from '../../donnees/preferences.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { fr } from '../../textes/francais.ts';
import { AIDE_COLONNES, COLONNE_VIDE, LISTE_SUIVIE, PUBLIEES, choisies } from '../../textes/videos.ts';
import { cleEtape, etapeDeCle } from './filtres.ts';
import { CarteColonne } from './LigneVideo.tsx';
import type { useClassement } from './classement.ts';

type Props = {
	videos: VideoVue[]; listes: ListeEtapes[]; selection: Set<string>; choisir: (selection: Set<string>) => void;
	choisi: string | null; quandChoisi: (id: string) => void; ouvrir: (id: string) => void; classer: ReturnType<typeof useClassement>['classer']; quandMenu: (evenement: MouseEvent, id: string) => void;
};

export function Colonnes({ videos, listes, selection, choisir, choisi, quandChoisi, ouvrir, classer, quandMenu }: Props) {
	const [voulue, setVoulue] = useState(() => lirePreference('liste-colonnes'));
	const liste = listes.find(({ id }) => id === voulue) ?? listes[0];
	const colonnes = [...(liste?.etapes.map(({ id, nom }) => ({ cle: `${liste.id}:${id}`, nom })) ?? []), { cle: 'publiee', nom: PUBLIEES }];
	const zone = useRef<HTMLDivElement>(null);
	const aSuivre = useRef<string | null>(null);
	const emportees = (id: string) => (selection.has(id) ? [...selection] : [id]);
	const { tirage, prendre } = useTirer<string[]>((ids, cible) => void classer(ids, etapeDeCle(cible)));

	// La carte déplacée au clavier change de colonne : le clavier la suit.
	useEffect(() => {
		if (aSuivre.current === null) return;
		const carte = zone.current?.querySelector(`[data-video="${aSuivre.current}"]`)?.closest<HTMLElement>('li');
		if (carte === null || carte === undefined || carte.contains(document.activeElement)) return;
		carte.focus();
		aSuivre.current = null;
	});

	const surTouche = (evenement: KeyboardEvent) => {
		const sens = { ArrowLeft: -1, ArrowRight: 1 }[evenement.key];
		const section = (evenement.target as Element).closest('[data-cible]');
		if (sens === undefined || section === null || evenement.metaKey || evenement.ctrlKey) return;
		const rang = colonnes.findIndex(({ cle }) => cle === section.getAttribute('data-cible'));
		if (evenement.altKey) {
			// Alt + flèche est aussi le retour arrière du navigateur.
			evenement.preventDefault();
			const vers = colonnes[rang + sens];
			if (vers === undefined || choisi === null) return;
			aSuivre.current = choisi;
			return void classer(emportees(choisi), etapeDeCle(vers.cle));
		}
		for (let suivant = rang + sens; suivant >= 0 && suivant < colonnes.length; suivant += sens) {
			const carte = zone.current?.querySelectorAll('[data-cible]')[suivant].querySelector<HTMLElement>('li[tabindex="0"]');
			if (!carte) continue;
			evenement.preventDefault();
			carte.focus();
			return carte.click();
		}
	};

	return (
		<>
			<div className="tete-colonnes">
				{listes.length > 1 && <Menu nom={LISTE_SUIVIE} texte={liste.nom} sections={[{ titre: LISTE_SUIVIE, unSeul: true, entrees: listes.map(({ id, nom }) => ({ cle: id, texte: nom, coche: id === liste.id, faire: () => { noterPreference('liste-colonnes', id); setVoulue(id); } })) }]} />}
				<p className="discret petit">{fr(AIDE_COLONNES)}</p>
			</div>
			<div className="colonnes defile" ref={zone} onKeyDown={surTouche}>
				{colonnes.map(({ cle, nom }) => {
					const siennes = videos.filter((video) => cleEtape(video.etape) === cle);
					return (
						<section key={cle} data-cible={cle} data-vise={tirage?.sur === cle || undefined} aria-label={fr(nom)}>
							<h2><span className="coupe">{fr(nom)}</span><span className="discret">{siennes.length}</span></h2>
							{siennes.length === 0 ? <p className="discret petit">{COLONNE_VIDE}</p> : (
								<Liste nom={nom} defile elements={siennes} cle={({ id }) => id} rendu={(video) => <CarteColonne video={video} />}
									choisi={choisi} quandChoisi={quandChoisi} selection={selection} quandSelection={choisir} quandOuvrir={ouvrir} quandMenu={quandMenu}
									quandPrendre={(evenement, id) => prendre(evenement, emportees(id))} />
							)}
						</section>
					);
				})}
			</div>
			{tirage && <div className="fantome" style={{ left: tirage.x, top: tirage.y }} aria-hidden>{tirage.objet.length > 1 ? choisies(tirage.objet.length) : fr(videos.find(({ id }) => id === tirage.objet[0])?.titre ?? '')}</div>}
		</>
	);
}
