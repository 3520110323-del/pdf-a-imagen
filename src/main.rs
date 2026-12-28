use eframe::egui;
use pdfium_render::prelude::*;
use std::{
    fs::{self, OpenOptions},
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};

fn pdfium() -> Result<Pdfium, String> {
    Pdfium::bind_to_system_library()
        .map(Pdfium::new)
        .map_err(|error| format!("No se pudo cargar PDFium: {error}. Consulta el README."))
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum OutputFormat {
    Png,
    Jpg,
}

struct ConversionRequest {
    pdf: PathBuf,
    destination: PathBuf,
    pages: Vec<usize>,
    dpi: u16,
    quality: u8,
    format: OutputFormat,
}

enum ConversionEvent {
    Progress { completed: usize, total: usize },
    Finished(Result<String, String>),
}

struct App {
    pdf: Option<PathBuf>,
    page_count: Option<usize>,
    destination: Option<PathBuf>,
    pages: String,
    dpi: u16,
    quality: u8,
    format: OutputFormat,
    status: String,
    progress: Option<(usize, usize)>,
    conversion_events: Option<Receiver<ConversionEvent>>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            pdf: None,
            page_count: None,
            destination: None,
            pages: "todas".into(),
            dpi: 150,
            quality: 90,
            format: OutputFormat::Png,
            status: String::new(),
            progress: None,
            conversion_events: None,
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.receive_conversion_events();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("PDF a imagen");

            let converting = self.conversion_events.is_some();
            if ui
                .add_enabled(!converting, egui::Button::new("Elegir PDF…"))
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("PDF", &["pdf"])
                    .pick_file()
                {
                    self.select_pdf(path);
                }
            }

            ui.label(
                self.pdf
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "Ningún PDF seleccionado".into()),
            );
            if let Some(count) = self.page_count {
                ui.label(format!("Páginas del documento: {count}"));
            }

            ui.horizontal(|ui| {
                ui.label("Páginas (todas, 1-3,5)");
                ui.add_enabled(!converting, egui::TextEdit::singleline(&mut self.pages));
            });
            ui.horizontal(|ui| {
                ui.label("Resolución (DPI)");
                ui.add_enabled(!converting, egui::Slider::new(&mut self.dpi, 36..=600));
            });
            ui.horizontal(|ui| {
                ui.label("Formato");
                ui.add_enabled_ui(!converting, |ui| {
                    egui::ComboBox::from_id_salt("format")
                        .selected_text(match self.format {
                            OutputFormat::Png => "PNG",
                            OutputFormat::Jpg => "JPG",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.format, OutputFormat::Png, "PNG");
                            ui.selectable_value(&mut self.format, OutputFormat::Jpg, "JPG");
                        });
                });
            });
            if matches!(self.format, OutputFormat::Jpg) {
                ui.add_enabled(
                    !converting,
                    egui::Slider::new(&mut self.quality, 1..=100).text("Calidad JPG"),
                );
            }

            if ui
                .add_enabled(!converting, egui::Button::new("Carpeta de destino…"))
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    self.destination = Some(path);
                }
            }
            ui.label(
                self.destination
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "Elige carpeta de destino".into()),
            );

            let can_convert = !converting
                && matches!(self.page_count, Some(count) if count > 0)
                && self.pdf.is_some()
                && self.destination.is_some();
            if ui
                .add_enabled(can_convert, egui::Button::new("Convertir"))
                .clicked()
            {
                self.start_conversion(ctx);
            }

            if let Some((completed, total)) = self.progress {
                let fraction = completed as f32 / total as f32;
                ui.add(
                    egui::ProgressBar::new(fraction)
                        .text(format!("Convirtiendo: {completed} de {total} páginas")),
                );
            }
            ui.label(&self.status);
        });

        if self.conversion_events.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

impl App {
    fn select_pdf(&mut self, path: PathBuf) {
        self.pdf = Some(path.clone());
        self.page_count = None;
        self.status.clear();

        match pdfium().and_then(|library| {
            library
                .load_pdf_from_file(&path, None)
                .map(|document| document.pages().len() as usize)
                .map_err(|error| format!("No se pudo abrir el PDF (protegido o dañado): {error}"))
        }) {
            Ok(count) => {
                self.page_count = Some(count);
                self.status = format!("PDF cargado: {count} páginas.");
            }
            Err(error) => self.status = error,
        }
    }

    fn start_conversion(&mut self, ctx: &egui::Context) {
        let Some(pdf) = self.pdf.clone() else {
            self.status = "Elige un PDF.".into();
            return;
        };
        let Some(destination) = self.destination.clone() else {
            self.status = "Elige una carpeta de destino.".into();
            return;
        };
        let Some(page_count) = self.page_count else {
            self.status = "No se pudo leer el PDF.".into();
            return;
        };
        let pages = match pdf_a_imagen::parse_pages(&self.pages, page_count) {
            Ok(pages) if !pages.is_empty() => pages,
            Ok(_) => {
                self.status = "El PDF no contiene páginas para convertir.".into();
                return;
            }
            Err(error) => {
                self.status = error;
                return;
            }
        };

        let request = ConversionRequest {
            pdf,
            destination,
            pages,
            dpi: self.dpi.clamp(36, 600),
            quality: self.quality.clamp(1, 100),
            format: self.format,
        };
        let total = request.pages.len();
        let (sender, receiver) = mpsc::channel();
        self.conversion_events = Some(receiver);
        self.progress = Some((0, total));
        self.status = "Preparando la conversión…".into();

        let repaint = ctx.clone();
        std::thread::spawn(move || {
            let result = convert(request, &sender);
            let _ = sender.send(ConversionEvent::Finished(result));
            repaint.request_repaint();
        });
    }

    fn receive_conversion_events(&mut self) {
        let mut finished = None;
        if let Some(receiver) = self.conversion_events.as_ref() {
            while let Ok(event) = receiver.try_recv() {
                match event {
                    ConversionEvent::Progress { completed, total } => {
                        self.progress = Some((completed, total));
                    }
                    ConversionEvent::Finished(result) => finished = Some(result),
                }
            }
        }

        if let Some(result) = finished {
            self.status = result.unwrap_or_else(|error| error);
            self.progress = None;
            self.conversion_events = None;
        }
    }
}

fn convert(
    request: ConversionRequest,
    progress: &Sender<ConversionEvent>,
) -> Result<String, String> {
    if !(36..=600).contains(&request.dpi) {
        return Err("DPI debe estar entre 36 y 600.".into());
    }
    if !request.destination.is_dir() {
        return Err("La carpeta de destino ya no existe o no es accesible.".into());
    }

    let library = pdfium()?;
    let document = library
        .load_pdf_from_file(&request.pdf, None)
        .map_err(|error| format!("No se pudo abrir el PDF (protegido o dañado): {error}"))?;

    let stem = request
        .pdf
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("documento");
    let (extension, image_format) = match request.format {
        OutputFormat::Png => ("png", image::ImageFormat::Png),
        OutputFormat::Jpg => ("jpg", image::ImageFormat::Jpeg),
    };
    let output_paths: Vec<_> = request
        .pages
        .iter()
        .map(|&page| pdf_a_imagen::output_path(&request.destination, stem, page, extension))
        .collect();

    if let Some(path) = output_paths.iter().find(|path| path.exists()) {
        return Err(format!(
            "Ya existe {}. No se sobrescribió ningún archivo.",
            path.display()
        ));
    }

    let total = request.pages.len();
    for (offset, (&page_index, path)) in request.pages.iter().zip(output_paths.iter()).enumerate() {
        let page = document
            .pages()
            .get(page_index as u16)
            .map_err(|error| error.to_string())?;
        let target_width = page.width().value / 72.0 * f32::from(request.dpi);
        if !target_width.is_finite() || target_width < 1.0 || target_width > i32::MAX as f32 {
            return Err(format!(
                "La página {} tiene dimensiones demasiado grandes para renderizar.",
                page_index + 1
            ));
        }
        let bitmap = page
            .render_with_config(
                &PdfRenderConfig::new().set_target_width(target_width.ceil() as i32),
            )
            .map_err(|error| error.to_string())?;
        let image = bitmap.as_image();
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    format!(
                        "Ya existe {}. No se sobrescribió ningún archivo.",
                        path.display()
                    )
                } else {
                    format!("No se pudo crear {}: {error}", path.display())
                }
            })?;

        let save_result = match request.format {
            OutputFormat::Png => image.write_to(&mut output, image_format),
            OutputFormat::Jpg => {
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut output, request.quality)
                    .encode_image(&image.to_rgb8())
            }
        };
        if let Err(error) = save_result {
            drop(output);
            fs::remove_file(path).map_err(|cleanup_error| {
                format!(
                    "Error guardando {}: {error}. Tampoco se pudo limpiar el archivo parcial: {cleanup_error}",
                    path.display()
                )
            })?;
            return Err(format!("Error guardando {}: {error}", path.display()));
        }

        let _ = progress.send(ConversionEvent::Progress {
            completed: offset + 1,
            total,
        });
    }

    Ok(format!("Listo: {total} imágenes guardadas."))
}

fn main() -> eframe::Result {
    eframe::run_native(
        "PDF a imagen",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::<App>::default())),
    )
}
