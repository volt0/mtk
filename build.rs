// use std::fs::File;
// use std::io::Write;
// use std::path::Path;
// use std::{env, fs};
//
// use shaderc::{CompileOptions, Compiler, ShaderKind};
//
// fn compile_shader(src_path: &str, stage: ShaderKind) -> Vec<u32> {
//     let src_path = Path::new(src_path);
//     let src = fs::read_to_string(src_path).unwrap();
//
//     Compiler::new()
//         .unwrap()
//         .compile_into_spirv(
//             src.as_str(),
//             stage,
//             src_path.to_str().unwrap(),
//             "main",
//             Some(&CompileOptions::new().unwrap()),
//         )
//         .map_err(|error| {
//             eprintln!("{}", error);
//             error
//         })
//         .unwrap()
//         .as_binary()
//         .into()
// }
//
// fn write_shader_spir(file: &mut File, const_name: &str, data: Vec<u32>) {
//     file.write_fmt(format_args!(
//         "pub const {}: [u32; {}] = {:?};\n\n",
//         const_name,
//         data.len(),
//         data
//     ))
//     .unwrap();
// }

fn main() {
    // let spir_term_vert = compile_shader("src/backend/shader.vert", ShaderKind::Vertex);
    // let spir_term_frag = compile_shader("src/backend/shader.frag", ShaderKind::Fragment);
    //
    // let out_path = env::var_os("OUT_DIR").unwrap();
    // let dest_path = Path::new(&out_path).join("shaders.rs");
    // let mut dest_file = File::create(dest_path).unwrap();
    // write_shader_spir(&mut dest_file, "SHADER_VERT", spir_term_vert);
    // write_shader_spir(&mut dest_file, "SHADER_FRAG", spir_term_frag);
    // dest_file.flush().unwrap();
}
