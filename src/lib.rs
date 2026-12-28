use std::path::{Path, PathBuf};

pub fn parse_pages(input: &str, total: usize) -> Result<Vec<usize>, String> {
    let s=input.trim(); if s.is_empty() { return Err("Indica páginas o usa 'todas'.".into()); }
    if s.eq_ignore_ascii_case("todas") { return Ok((0..total).collect()); }
    let mut out=Vec::new();
    for part in s.split(',') { let (a,b)=if let Some((a,b))=part.trim().split_once('-') {(a.trim().parse::<usize>().map_err(|_|"Rango inválido")?,b.trim().parse::<usize>().map_err(|_|"Rango inválido")?)} else {let n=part.trim().parse::<usize>().map_err(|_|"Página inválida")?;(n,n)};
        if a==0||b<a||b>total{return Err(format!("Rango fuera de 1–{total}."));} for n in a..=b {if !out.contains(&(n-1)){out.push(n-1)}} }
    Ok(out)
}
pub fn output_path(dir:&Path, stem:&str, page:usize, ext:&str)->PathBuf{dir.join(format!("{stem}_pagina_{:03}.{ext}",page+1))}
#[cfg(test)] mod tests {use super::*; #[test]fn ranges(){assert_eq!(parse_pages("1,3-4",5).unwrap(),vec![0,2,3]);} #[test]fn all(){assert_eq!(parse_pages("todas",2).unwrap(),vec![0,1]);} #[test]fn invalid(){assert!(parse_pages("0",4).is_err());assert!(parse_pages("5",4).is_err());} #[test]fn naming(){assert_eq!(output_path(Path::new("out"),"doc",0,"png"),PathBuf::from("out/doc_pagina_001.png"));}}
