use std::io;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::env;
use std::process::exit;
use xml::reader::{XmlEvent, EventReader};

struct Lexer<'a>
{
    content: &'a [char],
}

impl<'a> Lexer<'a> 
{
    fn new(content: &'a [char]) -> Self
    {
        Self{content}
    }

    fn trim_left(&mut self)
    {
        while self.content.len() > 0 && self.content[0].is_whitespace()
        {
            self.content = &self.content[1..];
        }
    }

	fn chop_from_left(&mut self, n: usize) -> &'a [char]
	{
		let token = &self.content[0..n];
		self.content = &self.content[n..];
		token
	}

	fn chop_while<P>(&mut self, mut predicate: P) -> &'a [char] where P: FnMut(&char) -> bool
	{
		let mut n = 0;
		while n < self.content.len() && predicate(&self.content[n])
		{
			n += 1;
		}
		
		self.chop_from_left(n)
	}

    fn next_token(&mut self) -> Option<&'a [char]>
    {
		self.trim_left();

		if self.content.len() == 0
		{
			return None
		}
		
		if self.content[0].is_numeric()
		{
			return Some(self.chop_while(|x| x.is_numeric()))
		}

		if self.content[0].is_alphabetic()
		{
			return Some(self.chop_while(|x| x.is_alphanumeric()))
		}
		
		Some(self.chop_from_left(1))
    }
}

impl<'a> Iterator for Lexer<'a>
{
	type Item = &'a [char];

	fn next(&mut self) -> Option<Self::Item>
	{
		self.next_token()
	}
}

fn read_whole_xml_file<P: AsRef<Path>>(file_path: P) -> io::Result<String>
{
    let file = File::open(file_path)?;
    let event_reader = EventReader::new(file);
    
    let mut buffer = String::new();
    
    for event in event_reader.into_iter()
    {
        if let XmlEvent::Characters(text) = event.expect("TODO"){
            buffer.push_str(&text);
			buffer.push_str(" ");
        }
    }

    Ok(buffer)
}

type TermFreq = HashMap<String, usize>;
type TFIndex = HashMap<PathBuf, TermFreq>;


fn check_index(index_path: &str) -> io::Result<()>
{
	let index_file = File::open(index_path)?;

	println!("Reading {index_path} index file");
	let tf_index: TFIndex = serde_json::from_reader(index_file).expect("serde shouldn't fail");
	println!("{index_path} contains {count} files", count = tf_index.len());
	Ok(())
}

fn index_folder(dir_path: &str) -> io::Result<()>
{
	let dir = fs::read_dir(dir_path)?;
	let mut tf_index = TFIndex::new();
	for file in dir
	{
		let file_path = file?.path();
		
		print!("Indexing {file_path:?}                                                       \r");

		let content = read_whole_xml_file(&file_path)?
    	.chars()
    	.collect::<Vec<_>>();

		let mut term_frequency = TermFreq::new();

		for token in Lexer::new(&content)
		{
			let term = token.iter().map(|x| x.to_ascii_uppercase()).collect::<String>();

			if let Some(freq) = term_frequency.get_mut(&term)
			{
				*freq+=1;
			} else
			{
				term_frequency.insert(term, 1);
			}
		}

		// let mut stats = term_frequency.iter().collect::<Vec<_>>();
		// stats.sort_by_key(|(_, f)| *f);
		// stats.reverse();

		tf_index.insert(file_path, term_frequency);
	}
	println!{"Finished indexing!                                    "};

	let index_path = "index.json";
	println!("Saving {index_path}...");
	let index_file = File::create(index_path)?;
	serde_json::to_writer(&index_file, &tf_index).expect("Serde works fine");

	Ok(())
}

fn main()
{
	let mut args = env::args();
	let _program = args.next().expect("Path to program is provided");

	let subcommand = args.next().unwrap_or_else(||{
		println!("Error: no subcommand is provided!");
		exit(1)
	});

	match subcommand.as_str()
	{
		"index" => {
			let dir_path = args.next().unwrap_or_else(|| {
				println!("ERROR: no directory is provided for {subcommand} subcommand");
				exit(1);
            });

			index_folder(&dir_path).unwrap_or_else(|err| {
				println!("ERROR: could not index folder {dir_path}: {err}");
				exit(1);
            });
		}
		"search" => {
			let index_path = args.next().unwrap_or_else(|| {
				println!("ERROR: no path to index is provided for {subcommand} subcommand");
				exit(1);
            });
			check_index(&index_path).unwrap_or_else(|err| {
				println!("ERROR: could not check index file {index_path}: {err}");
				exit(1);
			});
		},
		_ => {
			println!("ERROR: unknown subcommand: {subcommand}");
			exit(1)
		}
	}
}