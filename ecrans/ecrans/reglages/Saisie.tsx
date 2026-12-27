import { useEffect, useRef } from 'react';
import { NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import { fr } from '../../textes/francais.ts';

/** Un nom qui s'enregistre en quittant le champ ou avec Entrée, qui garde le clavier ; vide, il revient à ce qu'il était, sauf `videPermis`. Échap aussi. `refus` change après un refus : le champ reprend alors ce que Régie a gardé. */
export function Saisie({ nom, valeur, refus, videPermis = false, quand }: { nom: string; valeur: string; refus: number; videPermis?: boolean; quand: (valeur: string) => void }) {
	const champ = useRef<HTMLInputElement>(null);
	const connu = useRef(valeur);
	const remettre = () => { champ.current!.value = valeur; connu.current = valeur; };
	useEffect(remettre, [refus]);
	useEffect(() => {
		// Ce qui se tape pendant que Régie enregistre n'est pas remplacé.
		if (champ.current!.value.trim() === connu.current) remettre();
		else connu.current = valeur;
	}, [valeur]);
	const enregistrer = () => {
		const saisi = champ.current!.value.trim();
		if (saisi === '' && !videPermis) return remettre();
		if (saisi === connu.current) return;
		connu.current = saisi;
		quand(saisi);
	};
	return (
		<input ref={champ} className="saisie" type="text" autoComplete="off" maxLength={NOM_CARACTERES} aria-label={fr(nom)} defaultValue={valeur} onBlur={enregistrer}
			onKeyDown={({ key }) => { if (key === 'Escape') remettre(); if (key === 'Enter') enregistrer(); }} />
	);
}
