use crate::backend::instance::Instance;

#[derive(Default)]
pub struct ApplicationConfig {}

pub trait ApplicationContext {}

pub fn run_application(config: ApplicationConfig, ctor: impl FnOnce(&dyn ApplicationContext)) {
    let instance = Instance::new();
    instance.run();
}
