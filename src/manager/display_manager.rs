use std::ops::{Deref, DerefMut};
use crate::draw::{Displayable};
use crate::manager::draw_manager::DrawManager;
use crate::utility::Transform;

pub struct DisplayManager<S:Displayable, T> where T: Transform<S::P> {
    base: DrawManager<S>,
    pub transform: T,
    transformed: Vec<S>,
}

impl<S:Displayable, T:Transform<S::P>> Deref for DisplayManager<S, T> {
    type Target = DrawManager<S>;
    fn deref(&self) -> &Self::Target { &self.base }
}

impl<S:Displayable, T:Transform<S::P>> DerefMut for DisplayManager<S, T> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}


impl<S:Displayable, T:Transform<S::P>> DisplayManager<S, T> {
    pub fn new(transform : T) -> Self {
        Self { base: DrawManager::new(), transform, transformed: vec![] }
    }

    pub fn apply_transform(&mut self) {
        while self.shape_list.len() > self.transformed.len() {
            self.transformed.push(self.shape_list[self.transformed.len()]);
        }
        for i in 0..self.shape_list.len(){
            if self.shape_used[i] {
                self.transformed[i] = self.shape_list[i].apply_transform(self.transform);
            }
        }
    }

    pub fn display_shape(&mut self){
        while self.shape_list.len() > self.transformed.len() {
            self.transformed.push(self.shape_list[self.transformed.len()]);
        }
        for i in 0..self.shape_list.len(){
            if self.shape_used[i] {
                self.transformed[i].draw();
            }
        }
    }
}