impl Microwave {
    pub(super) fn grip_clear164(&self,actor:Vec3,opening:bool)->bool {
        self.clear_swing(actor,opening)
    }
    pub(super) fn grip_write164(&mut self,next:f32) {
        // Pause on actual door movement, never on a click inside slop.
        // Remaining, load, ready, presets, rotation and heat are untouched.
        if next>self.door+f32::EPSILON{self.powered=false;}
        self.door=next;
    }
}
