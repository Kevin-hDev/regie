import { useState } from 'react';
import { Affiche } from '../composants/Affiche.tsx';
import { Bouton } from '../composants/Bouton.tsx';
import { Groupe } from '../composants/Groupe.tsx';
import { Liste } from '../composants/Liste.tsx';
import { Poignee } from '../composants/Poignee.tsx';
import { Tableau, type Tri } from '../composants/Tableau.tsx';
import { Cas } from './Cas.tsx';

const VIDEOS = [{ id: 'a', titre: 'Le chat du matin', vues: 156 }, { id: 'b', titre: 'La recette des crêpes, pas à pas et sans rien oublier', vues: 1961 }, { id: 'c', titre: 'Une balade en forêt', vues: null }];
type Video = (typeof VIDEOS)[number];
const LONGUE = Array.from({ length: 500 }, (_, rang) => ({ id: `n${rang}`, titre: `Vidéo ${rang + 1}`, vues: null }));

export function Listes() {
	const [choisi, setChoisi] = useState<string | null>('b');
	const [tri, setTri] = useState<Tri>({ colonne: 'titre', descendant: false });
	const [selection, setSelection] = useState(new Set(['n1', 'n2']));
	const [coches, setCoches] = useState(new Set(['a']));
	const [clavier, setClavier] = useState<string | null>('n1');
	const commun = { elements: VIDEOS, cle: ({ id }: Video) => id, choisi, quandChoisi: setChoisi };
	return (
		<section aria-label="Listes">
			<h2>Listes</h2>
			<Cas titre="Liste" large><Liste {...commun} nom="Vidéos en lignes" rendu={({ titre }) => <div className="rangee"><Affiche adresse={null} petite /><span className="coupe">{titre}</span></div>} /></Cas>
			<Cas titre="Grille" large><Liste {...commun} grille nom="Vidéos en grille" rendu={({ titre }) => <div><Affiche adresse={null} /><p className="coupe">{titre}</p></div>} /></Cas>
			<Cas titre="Liste longue à plusieurs choix" large>
				<div style={{ height: 'calc(var(--ligne-liste) * 6)' }}>
					<Liste defile elements={LONGUE} cle={({ id }) => id} choisi={clavier} quandChoisi={setClavier} selection={selection} quandSelection={setSelection} nom="Cinq cents vidéos" rendu={({ titre }) => <div className="rangee"><Affiche adresse={null} petite /><span className="coupe">{titre}</span></div>} />
				</div>
			</Cas>
			<Cas titre="Liste à cases" large><Liste {...commun} cases="toujours" selection={coches} quandSelection={setCoches} nom="Vidéos à cocher" rendu={({ titre }) => <div className="rangee"><Affiche adresse={null} petite /><span className="coupe">{titre}</span></div>} /></Cas>
			<Cas titre="Tableau" large>
				<Tableau nom="Chiffres" lignes={VIDEOS} cle={({ id }) => id} triPar={tri} quandTri={setTri} colonnes={[{ cle: 'titre', titre: 'Titre', rendu: ({ titre }) => titre, tri: ({ titre }) => titre }, { cle: 'vues', titre: 'Vues', nombre: true, rendu: ({ vues }) => vues ?? 'non notée', tri: ({ vues }) => vues }]} />
			</Cas>
			<Cas titre="Groupe" large><Groupe nom="À finir" memoire="planche" resume="3 vidéos" action={<Bouton genre="lien">Tout voir</Bouton>}><p>Le contenu du groupe.</p></Groupe></Cas>
			<Cas titre="Poignée" large><div className="boite-reglee"><div className="zone-reglee" /><Poignee nom="Largeur de l'aperçu" garde="planche" variable="--apercu" zone=".zone-reglee" vers="droite" min={200} max={400} /></div></Cas>
		</section>
	);
}
