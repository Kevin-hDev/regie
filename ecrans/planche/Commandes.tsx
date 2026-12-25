import { Gauge, List, Grid2x2, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { Bouton, BoutonIcone } from '../composants/Bouton.tsx';
import { Capsule } from '../composants/Capsule.tsx';
import { Champ, Recherche } from '../composants/Champ.tsx';
import { ChampDate } from '../composants/ChampDate.tsx';
import { Copier } from '../composants/Copier.tsx';
import { Curseur } from '../composants/Curseur.tsx';
import { Interrupteur } from '../composants/Interrupteur.tsx';
import { Menu } from '../composants/Menu.tsx';
import { Cas } from './Cas.tsx';

export function Commandes() {
	const [vue, setVue] = useState<'liste' | 'grille'>('liste');
	const [oui, setOui] = useState(true);
	const [texte, setTexte] = useState('Un titre');
	const [cherche, setCherche] = useState('chat');
	const [volume, setVolume] = useState(-19);
	const [coche, setCoche] = useState('1');
	const [quand, setQuand] = useState({ jour: '25 décembre', heure: '17h30' });
	return (
		<section aria-label="Commandes">
			<h2>Commandes</h2>
			<Cas titre="Boutons">
				<div className="rangee"><Bouton>Normal</Bouton><Bouton genre="fort">Fort</Bouton><Bouton genre="lien">Lien</Bouton><Bouton enCours>En cours</Bouton><Bouton disabled>Coupé</Bouton></div>
				<div className="rangee"><BoutonIcone icone={Trash2} nom="Supprimer" touche="Suppr" /><Copier texte="Texte à copier" quoi="la légende" /></div>
			</Cas>
			<Cas titre="Choix">
				<Capsule nom="Vue" valeur={vue} quand={setVue} choix={[{ valeur: 'liste', texte: 'Liste', icone: List }, { valeur: 'grille', texte: 'Grille', icone: Grid2x2 }]} />
				<Capsule nom="Onglets" valeur={vue} quand={setVue} onglets="zone-onglets" choix={[{ valeur: 'liste', texte: 'Retours', compte: 2 }, { valeur: 'grille', texte: 'Script' }]} />
				<div id="zone-onglets" role="tabpanel" aria-label="Contenu de l'onglet" className="discret">Contenu de l'onglet</div>
				<Menu nom="Vitesse" icone={Gauge} actif sections={[{ titre: 'Vitesse', unSeul: true, entrees: ['1', '2'].map((cle) => ({ cle, texte: `× ${cle}`, coche: coche === cle, faire: () => setCoche(cle) })) }]} />
				<Menu nom="Trier" texte="Par date" sections={[{ entrees: [{ cle: 'date', texte: 'Par date', faire: () => {} }] }]} />
				<Interrupteur nom="Allumé" valeur={oui} quand={setOui} />
				<Interrupteur nom="Éteint" valeur={!oui} quand={(valeur) => setOui(!valeur)} />
			</Cas>
			<Cas titre="Saisies">
				<Champ nom="Titre" valeur={texte} quand={setTexte} aide="Deux mille caractères au plus." />
				<Champ nom="Retour" valeur="" quand={() => {}} erreur="Écris une phrase." exemple="Le son est trop fort" />
				<Champ nom="Notes" valeur="Sur plusieurs lignes" quand={() => {}} lignes={3} />
				<ChampDate nom="Jour" valeur={quand} quand={(suite) => setQuand({ ...quand, ...suite })} faux={{ heure: 'Écris une heure.' }} />
				<Recherche nom="Rechercher une vidéo" valeur={cherche} quand={setCherche} />
				<Curseur nom="Volume" valeur={volume} min={-40} max={10} pas={1} texte={`${volume} dB`} quand={setVolume} />
				<Curseur nom="Coupé" valeur={3} min={0} max={10} pas={1} texte="3 s" quand={() => {}} desactive />
			</Cas>
		</section>
	);
}
