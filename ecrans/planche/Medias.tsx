import { Lecteur } from '../lecteur/Lecteur.tsx';
import { Onde, Piste, Pistes } from '../lecteur/Pistes.tsx';
import { useLecteur } from '../lecteur/useLecteur.ts';
import { Ecoute } from '../son/Ecoute.tsx';
import { Cas } from './Cas.tsx';

const PICS = Array.from({ length: 80 }, (_, rang) => Math.abs(Math.sin(rang / 3)));

export function Medias() {
	const lecteur = useLecteur({ dureeConnue: 60, avecImage: true });
	return (
		<section aria-label="Médias">
			<h2>Lecteur et son</h2>
			<Cas titre="Lecteur sans copie" large><div style={{ display: 'grid', height: '320px' }}><Lecteur lecteur={lecteur} adresse={null} affiche={null} illisible={null} absence={<p>Cette vidéo n'a pas encore de fichier.</p>} /></div></Cas>
			<Cas titre="Pistes" large>
				<Pistes lecteur={lecteur} reperes={[{ cle: 'a', instantS: 12, nom: 'Retour à 0:12', ouvert: true, aller: () => {} }]}>
					<Piste nom="Voix" className="voix"><Onde pics={PICS} /></Piste>
					<Piste nom="Musique"><span className="a-poser">Musique à poser</span></Piste>
				</Pistes>
			</Cas>
			<Cas titre="Écoute d'un morceau" large><Ecoute adresse="data:," dureeS={90} titre="Matin calme" /></Cas>
		</section>
	);
}
