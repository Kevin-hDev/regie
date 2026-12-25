// Le volet Couverture : l'image de départ, son aperçu au format de la vidéo, et sa fabrication.
import { Camera, ImagePlus, Images } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { useInstant } from '../../../lecteur/useInstant.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { DepartCouverture } from '../../../plateforme/contrat/DepartCouverture.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { RENONCER } from '../../../textes/composants.ts';
import * as T from '../../../textes/couverture.ts';
import { fr } from '../../../textes/francais.ts';
import { horloge } from '../../../textes/temps.ts';
import { Apercu, type Image } from './Apercu.tsx';
import { VOLET, imageSeule } from './depot.ts';
import { ImagesBibliotheque } from './ImagesBibliotheque.tsx';
import './couverture.css';

type Choisie = { depart: DepartCouverture; image: Image };
type Props = {
	video: Id; lecteur: Lecteur; /** La vidéo se lit ici, et elle a une image. */ avecImage: boolean; /** Largeur sur hauteur ; null : un son, sa couverture est carrée. */ format: number | null;
	/** Celle de la vidéo en ce moment, prête à mettre dans une image. */ posee: string | null;
};

const PrendreIci = ({ lecteur, prendre }: { lecteur: Lecteur; prendre: () => void }) => <Bouton icone={Camera} onClick={prendre}>{T.imageA(horloge(useInstant(lecteur, 0.1), { dixieme: true }))}</Bouton>;

export function VoletCouverture({ video, lecteur, avecImage, format, posee }: Props) {
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	const dire = useAvis();
	const [choisie, setChoisie] = useState<Choisie | null>(null);
	const [bibliotheque, setBibliotheque] = useState(false);
	const [erreur, setErreur] = useState<string | null>(null);
	const choix = useRef<HTMLDivElement>(null);
	const prendre = (depart: DepartCouverture, image: Image) => { setErreur(null); setChoisie({ depart, image }); };
	const prendreFichier = (lieu: string) => prendre({ type: 'fichier', lieu }, { type: 'nom', nom: lieu.split(/[\\/]/).at(-1)! });

	useEffect(() => plateforme.quandDepot((lieux) => { const lieu = imageSeule(lieux); if (lieu !== null) prendreFichier(lieu); }), [plateforme]);

	const prendreInstant = () => {
		const element = lecteur.element();
		if (element === null) return;
		lecteur.pause();
		// L'image à l'écran, gardée telle quelle : le trait peut bouger ensuite.
		const toile = document.createElement('canvas');
		toile.width = element.videoWidth;
		toile.height = element.videoHeight;
		toile.getContext('2d')!.drawImage(element, 0, 0);
		prendre({ type: 'instant', instant_s: lecteur.instant() }, { type: 'toile', toile });
	};
	const choisirFichier = () => plateforme.choisirFichiers('image').then(([lieu]) => { if (lieu !== undefined) prendreFichier(lieu); }, (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	const rendreLeClavier = () => requestAnimationFrame(() => { if (document.activeElement === document.body) choix.current?.querySelector('button')?.focus(); });
	const fabriquer = () => {
		if (choisie === null) return;
		setErreur(null);
		agir({ type: 'fabriquer_couverture', video, depart: choisie.depart }).then((fait) => { setChoisie(null); setBibliotheque(false); rendreLeClavier(); direAvecAnnuler(T.FABRIQUEE, fait); }, (cause: unknown) => setErreur(enErreur(cause).message));
	};
	const image: Image | null = choisie?.image ?? (posee === null ? null : { type: 'adresse', adresse: posee });
	return (
		<div className={VOLET}>
			<Apercu image={image} format={format} />
			{image !== null && format !== null && <p className="discret">{fr(T.CADRE)}</p>}
			{choisie !== null && choisie.depart.type !== 'instant' && <p className="discret">{fr(T.ENTIERE)}</p>}
			{erreur !== null && <p className="souci" role="alert">{fr(erreur)}</p>}
			{choisie !== null && (
				<div className="boutons">
					<Bouton onClick={() => { setChoisie(null); setErreur(null); rendreLeClavier(); }}>{RENONCER}</Bouton>
					<Bouton genre="fort" enCours={enCours} onClick={fabriquer}>{T.FABRIQUER}</Bouton>
				</div>
			)}
			<div ref={choix} className="departs" role="group" aria-label={T.DEPARTS}>
				{avecImage && <PrendreIci lecteur={lecteur} prendre={prendreInstant} />}
				<Bouton icone={ImagePlus} onClick={() => void choisirFichier()}>{T.CHOISIR_FICHIER}</Bouton>
				<Bouton icone={Images} aria-expanded={bibliotheque} onClick={() => setBibliotheque(!bibliotheque)}>{bibliotheque ? T.FERMER_BIBLIOTHEQUE : T.DE_LA_BIBLIOTHEQUE}</Bouton>
			</div>
			{bibliotheque && <ImagesBibliotheque choisie={choisie?.depart.type === 'element' ? choisie.depart.element : null} choisir={({ id, adresse }) => prendre({ type: 'element', element: id }, { type: 'adresse', adresse: plateforme.media(adresse!) })} />}
		</div>
	);
}
