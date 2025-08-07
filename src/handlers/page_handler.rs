use std::{io::Error, fs};
use super::home_handler::Frontmatter;
use actix_web::{web, get, Responder, HttpResponse};
use pulldown_cmark::{Options, Parser};

pub fn extract_markdown(page_name: &str) -> Result<String, Error> {
	let markdown = match fs::read_to_string(format!("./pages/{}/page.md", page_name)) {
		Ok(markdown) => markdown,
		Err(e) => {
			eprintln!("{:?}", e);
			return Err(e)
		}
	};

    Ok(markdown)
}

pub fn extract_frontmatter(page_name: &str) -> Result<Frontmatter, Error> {
	let frontmatter_input =	match fs::read_to_string(format!("./pages/{}/page_frontmatter.toml", page_name)) {
		Ok(s) => s,
		Err(e) => {
			eprintln!("{:?}", e);
			return Err(e)
		}
	};

	let frontmatter = match toml::from_str(&frontmatter_input) {
		Ok(fm) => fm,
		Err(e) => {
			eprintln!("{:?}", e);
			return Err(Error::new(std::io::ErrorKind::Other, "could not find page frontmatter"))
		}
	};

    Ok(frontmatter)
}

#[get("/pages/{page_name}")]
pub async fn page(
	tmpl: web::Data<tera::Tera>,
	page_name: web::Path<String>,
) -> impl Responder {
	let mut context = tera::Context::new();
	context.insert("current_page", page_name.as_str());

	let options = Options::empty();

	let markdown_input = match extract_markdown(&page_name) {
		Ok(s) => s,
		Err(e) => {
			eprintln!("{:?}", e);
			return HttpResponse::NotFound()
				.content_type("text/html")
				.body("<p>Could not find page - sorry!</p>")
		}
	};

	let frontmatter = match extract_frontmatter(&page_name) {
		Ok(s) => s,
		Err(e) => {
			eprintln!("{:?}", e);
			return HttpResponse::NotFound()
				.content_type("text/html")
				.body("<p>Could not find page - sorry!</p>")
		}
	};
	
	let parser = Parser::new_ext(&markdown_input, options);

	let mut html_output = String::new();
	pulldown_cmark::html::push_html(&mut html_output, parser);

	context.insert("page", &html_output);
	context.insert("meta_data", &frontmatter);

	match tmpl.render("page.html", &context) {
		Ok(s) => HttpResponse::Ok().content_type("text/html").body(s),	
		Err(e) => {
			eprintln!("{:?}", e);
			return HttpResponse::NotFound()
				.content_type("text/html")
				.body("<p>Could not find page - sorry!</p>")
		}
	}
}
