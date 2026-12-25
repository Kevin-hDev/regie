// Les images de la bibliothèque, à choisir comme départ d'une couverture.
import { useEffect, useRef, useState } from 'react';
import { Recherche } from '../../../composants/Champ.tsx';
import { Infobulle } from '../../../composants/Infobulle.tsx';
import { useMorceaux } from '../../../composants/useMorceaux.ts';
import { Zone } from '../../../composants/Zone.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { ElementVu } from '../../../plateforme/contrat/ElementVu.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import * as T from '../../../textes/couverture.ts';
import { contient, fr } from '../../../textes/francais.ts';

export function ImagesBibliotheque({ choisie, choisir }: { choisie: Id | null; choisir: (image: ElementVu) => void }) {
	const plateforme = usePlateforme();
	const { donnees, etat, reessayer } = useLecture({ type: 'bibliotheque' });
	const [mots, setMots] = useState('');
	const images = (donnees ?? []).filter(({ rayon }) => rayon === 'image');
	const trouvees = images.filter(({ titre, auteur, etiquettes }) => contient([titre, auteur ?? '', ...etiquettes].join(' '), mots));
	const { visibles, reste, fin } = useMorceaux(trouvees.length, mots);
	const section = useRef<HTMLElement>(null);
	const lues = donnees !== undefined;
	// Dans une fenêtre basse, elles s'ouvrent sous le bas du volet : on croirait que rien ne s'est passé.
	useEffect(() => { section.current!.scrollIntoView({ block: 'nearest' }); }, [lues]);
	return (
		<section ref={section} className="images-bibliotheque">
			<Recherche nom={T.CHERCHER_IMAGE} valeur={mots} quand={setMots} />
			<Zone etat={etat} vide={trouvees.length === 0} siVide={images.length === 0 ? T.AUCUNE_IMAGE : T.AUCUN_RESULTAT} reessayer={reessayer}>
				<ul aria-label={T.IMAGES}>
					{trouvees.slice(0, visibles).map((image) => {
						const nom = image.adresse === null ? T.imageAbsente(image.titre) : image.titre;
						const vignette = image.vignette ?? image.adresse;
						return (
							<li key={image.id}>
								<Infobulle texte={nom}>
									<button type="button" aria-label={fr(nom)} aria-pressed={image.id === choisie} aria-disabled={image.adresse === null || undefined} onClick={() => { if (image.adresse !== null) choisir(image); }}>
										{vignette === null ? <span className="coupe">{fr(image.titre)}</span> : <img src={plateforme.media(vignette)} alt="" loading="lazy" />}
									</button>
								</Infobulle>
							</li>
						);
					})}
				</ul>
				{reste && <div key={visibles} ref={fin} aria-hidden className="fin-de-liste" />}
			</Zone>
		</section>
	);
}
