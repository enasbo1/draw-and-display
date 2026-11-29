use crate::draw::Draw;

pub struct DrawManager<S:Draw> {
    pub(super) shape_list : Vec<S>,
    pub(super) shape_used : Vec<bool>,
}

impl<S:Draw> DrawManager<S> {
    pub const fn new() -> Self {
        DrawManager {
            shape_list: vec![],
            shape_used: vec![]
        }
    }
    pub fn add_shape(&mut self, shape: S) -> usize{
        assert_eq!(self.shape_list.len(), self.shape_used.len());
        for i in 0..self.shape_used.len(){
            if !self.shape_used[i] {
                self.shape_list[i] = shape;
                self.shape_used[i] = true;
                return i;
            }
        }
        self.shape_list.push(shape);
        self.shape_used.push(true);
        self.shape_list.len() - 1
    }

    pub fn edit_shape(&mut self, shape: S, index: usize) {
        assert_eq!(self.shape_list.len(), self.shape_used.len());
        assert!(index < self.shape_list.len());
        self.shape_list[index] = shape;
    }

    pub fn delete_shape(&mut self, index: usize) {
        assert_eq!(self.shape_list.len(), self.shape_used.len());
        self.shape_used[index] = false;
    }

    pub fn draw_shape(&self){
        for i in 0..self.shape_list.len(){
            if self.shape_used[i] {
                self.shape_list[i].draw();
            }
        }
    }
}