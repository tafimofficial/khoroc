/// Ultra-light, crisp 60fps exponential smoothing.
pub fn smooth_towards(val: &mut f32, target: f32, speed: f32, dt: f32) -> bool {
    let diff = target - *val;
    if diff.abs() < 0.002 {
        *val = target;
        return false;
    }
    *val += diff * (1.0 - (-speed * dt).exp());
    true
}

/// Butter-smooth frame-rate-independent mobile kinetic scroller.
#[derive(Debug, Clone, Default)]
pub struct Scroller {
    pub offset: f32,
    pub velocity: f32,
    pub dragging: bool,
    pub drag_dist: f32,
    pub last_y: f32,
    pub max_offset: f32,
    pub inst_vel: f32,
}

impl Scroller {
    pub fn reset(&mut self) {
        self.offset = 0.0;
        self.velocity = 0.0;
        self.dragging = false;
        self.drag_dist = 0.0;
        self.inst_vel = 0.0;
    }

    pub fn just_dragged(&self) -> bool {
        self.drag_dist > 10.0
    }

    /// Returns `true` if still scrolling/animating so UI requests next vsync frame cleanly.
    pub fn update(&mut self, ctx: &egui::Context, viewport: egui::Rect, content_h: f32, dt: f32, blocked: bool) -> bool {
        self.max_offset = (content_h - viewport.height()).max(0.0);
        let mut active = false;

        let (pressed, down, pos_opt, wheel) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.latest_pos(),
                i.smooth_scroll_delta.y,
            )
        });

        if !blocked && wheel.abs() > 0.1 {
            if let Some(p) = pos_opt {
                if viewport.contains(p) {
                    self.offset = (self.offset - wheel).clamp(0.0, self.max_offset);
                    self.velocity = 0.0;
                    active = true;
                }
            }
        }

        if blocked {
            self.dragging = false;
            return false;
        }

        if pressed {
            if let Some(p) = pos_opt {
                if viewport.contains(p) {
                    self.dragging = true;
                    self.drag_dist = 0.0;
                    self.last_y = p.y;
                    self.velocity = 0.0;
                    self.inst_vel = 0.0;
                }
            }
        } else if self.dragging && down {
            if let Some(p) = pos_opt {
                let dy = self.last_y - p.y;
                self.last_y = p.y;
                self.drag_dist += dy.abs();
                if self.drag_dist > 4.0 {
                    let res = if self.offset < 0.0 || self.offset > self.max_offset { 0.3 } else { 1.0 };
                    self.offset += dy * res;
                    let v = dy / dt.max(0.008);
                    self.inst_vel = self.inst_vel * 0.45 + v * 0.55;
                    active = true;
                }
            }
        } else if self.dragging {
            self.dragging = false;
            if self.drag_dist > 10.0 {
                self.velocity = self.inst_vel.clamp(-3600.0, 3600.0);
                active = true;
            }
        }

        if !self.dragging {
            if self.offset < 0.0 {
                self.offset *= (-14.0 * dt).exp();
                self.velocity = 0.0;
                if self.offset.abs() < 0.5 {
                    self.offset = 0.0;
                } else {
                    active = true;
                }
            } else if self.offset > self.max_offset {
                let over = self.offset - self.max_offset;
                self.offset = self.max_offset + over * (-14.0 * dt).exp();
                self.velocity = 0.0;
                if (self.offset - self.max_offset).abs() < 0.5 {
                    self.offset = self.max_offset;
                } else {
                    active = true;
                }
            } else if self.velocity.abs() > 12.0 {
                self.offset += self.velocity * dt;
                self.velocity *= (-4.8 * dt).exp();
                active = true;
            } else {
                self.velocity = 0.0;
            }
        }
        active
    }
}
