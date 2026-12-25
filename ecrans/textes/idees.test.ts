import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ouvrirLeLien } from './idees.ts';

test('le menu dit chez qui le lien mène, même déguisé', () => {
	assert.equal(ouvrirLeLien('https://exemple.test/chaise?a=1'), 'Ouvrir le lien (exemple.test)');
	assert.equal(ouvrirLeLien(`https://${['connu.test', 'pirate.test'].join('@')}/`), 'Ouvrir le lien (pirate.test)');
	assert.match(ouvrirLeLien(`https://connu.test.${'a'.repeat(50)}.pirate.test/`), /^Ouvrir le lien \(…a+\.pirate\.test\)$/);
});
