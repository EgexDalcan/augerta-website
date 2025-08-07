use actix_web::{get, web, HttpResponse, Responder};
use pulldown_cmark::{Options, Parser};
use serde::{Deserialize, Serialize};
use std::{fs, io::Error};
use ignore::WalkBuilder;

use crate::handlers::page_handler::{extract_frontmatter, extract_markdown};

#[derive(Serialize, Deserialize, Debug)]
pub struct Frontmatter {
    title: String,
    file_name: String,
    description: String,
    posted: String,
    tags: Vec<String>,
}

fn find_all_frontmatters() -> Result<Vec<Frontmatter>, Error> {
    let mut t = ignore::types::TypesBuilder::new();
    t.add_defaults();
    let toml = match t.select("toml").build() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{:}", e);
            return Err(Error::new(std::io::ErrorKind::Other, 
            "could not build toml file type matcher"))
        }
    };

    let file_walker = WalkBuilder::new("./pages").types(toml).build();

    let mut frontmatters = Vec::new();
    for frontmatter in file_walker {
        match frontmatter {
            Ok(fm) => {
                if fm.path().is_file() {
                    let fm_content = fs::read_to_string(fm.path())?;
                    // TODO: FIX THIS!!!
                    let frontmatter: Frontmatter = toml::from_str(&fm_content).unwrap();

                    frontmatters.push(frontmatter);
                }
            }
            Err(e) => {
                eprintln!("{:}", e);
                return Err(Error::new(std::io::ErrorKind::NotFound, "could not locate frontmatter file"))
            }
        }
    }

    Ok(frontmatters)
}

#[get("/")]
pub async fn index(templates: web::Data<tera::Tera>) -> impl Responder {
    let mut context = tera::Context::new();

    let options = Options::empty();

    let frontmatters = match find_all_frontmatters() {
        Ok(fm) => fm,
        Err(e) => {
            eprintln!("{:?}", e);
            return HttpResponse::InternalServerError()
                .content_type("text/html")
                .body("<p>Something went wrong!</p>");
        }
    };

    let frontmatter = match extract_frontmatter("home-page") {
		Ok(s) => s,
		Err(e) => {
			eprintln!("{:?}", e);
			return HttpResponse::NotFound()
				.content_type("text/html")
				.body("<p>Could not find page - sorry!</p>")
		}
	};

    let markdown_input = match extract_markdown("home-page") {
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
    context.insert("pages", &frontmatters);
    context.insert("current_page", "home");

    match templates.render("page.html", &context) {
		Ok(s) => HttpResponse::Ok().content_type("text/html").body(s),	
		Err(e) => {
			eprintln!("{:?}", e);
			return HttpResponse::NotFound()
				.content_type("text/html")
				.body("<p>Could not find page - sorry!</p>")
		}
	}
}
