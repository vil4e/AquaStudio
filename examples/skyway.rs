//! Создаёт сцену, которую можно открыть в Aqua Studio или экспортировать в EXE.
use aqua::scene::{Kind::*, Object, Scene, UP, V};
use std::{env, io, path::PathBuf};

fn main() -> io::Result<()> {
    let path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| "Skyway.aqua".into());
    if path.exists() {
        return Err(io::Error::other("Выберите новое имя сцены"));
    }
    let mut level = Scene::empty();
    level.name = "Небесная тропа".into();
    level.water = [48, 139, 255];
    level.clouds = 0.31;
    level.objects[0].color = [243, 86, 164];
    level.objects[1].size = 3.4;
    level.objects.push(Object::new(Flowers, V(1.4, 0., 0.8)));
    level.objects.push(Object::new(Tree, V(-2., 0., -1.)));
    for i in 0..6 {
        let x = if i % 2 == 0 { 0.72 } else { -0.72 };
        let p = V(x, i as f32 * 0.32, -4.8 - i as f32 * 3.55);
        let mut block = Object::new(Block, p);
        block.color = if i % 2 == 0 {
            [255, 97, 164]
        } else {
            [0, 200, 248]
        };
        level.objects.push(block);
        level.objects.push(Object::new(Star, p + UP * 1.15));
    }
    let end = V(0., 1.6, -27.);
    let mut island = Object::new(Island, end);
    island.size = 3.35;
    level.objects.extend([
        island,
        Object::new(Gate, end),
        Object::new(Turbine, end + V(2., 0., -1.)),
    ]);
    level.save(&path)
}
