//! La forme de chaque action et de ce qu'elle contient, tirée des types eux-mêmes : ce qu'une IA en lit ne peut pas s'en écarter.
use crate::Action;
use std::any::TypeId;
use std::collections::HashSet;
use ts_rs::{Config, TypeVisitor, TS};

#[derive(Default)]
struct Formes {
    vues: HashSet<TypeId>,
    textes: Vec<String>,
    reglage: Config,
}

impl TypeVisitor for Formes {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        // Sans fichier à lui, c'est un type de base : il n'a pas de déclaration, et `decl` s'arrêterait net.
        if T::output_path().is_none() || !self.vues.insert(TypeId::of::<T>()) {
            return;
        }
        self.textes.push(format!("{}{}", T::docs().unwrap_or_default(), T::decl(&self.reglage)));
        T::visit_dependencies(self);
    }
}

/// `Action` d'abord, une par ligne, puis les types qu'elle nomme.
pub fn formes_des_actions() -> String {
    let mut formes = Formes::default();
    formes.visit::<Action>();
    formes.textes.join("\n").replace(" | { \"type\": ", "\n| { \"type\": ")
}
