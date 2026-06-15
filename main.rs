use std::io;
use std::fs::{self, File};
use std::path::Path;
use std::collections::HashMap;
use xml::reader::{XmlEvent, EventReader};

#[derive(Debug)]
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


fn index_document(doc_content: &str) -> HashMap<String, usize>
{
    todo!("Not implemented")
}

fn read_whole_xml_file<P: AsRef<Path>>(file_path: P) -> io::Result<String>
{
    let file = File::open(file_path)?;
    let eventReader = EventReader::new(file);
    
    let mut buffer = String::new();
    
    for event in eventReader.into_iter()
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

fn main() -> io::Result<()>
{
    //let all_docs = HashMap<Path, HashMap<String, usize>>::new()

	let dir_path = "TestData/gl4";
	let dir = fs::read_dir(dir_path)?;
	let mut tf_index = TFIndex::new();
	for file in dir
	{
		let file_path = file?.path();
		let content = read_whole_xml_file(&file_path)?
    	.chars()
    	.collect::<Vec<_>>();

		let mut termFrequency = TermFreq::new();

		for token in Lexer::new(&content)
		{
			let term = token.iter().map(|x| x.to_ascii_uppercase()).collect::<String>();

			if let Some(freq) = termFrequency.get_mut(&term)
			{
				*freq+=1;
			} else
			{
				termFrequency.insert(term, 1);
			}
		}

		let mut stats = termFrequency.iter().collect::<Vec<_>>();
		stats.sort_by_key(|(_, f)| *f);
		stats.reverse();

		println!("{file_path:?}");
		tf_index.insert(file_path, termFrequency);
		for (term, freq) in stats.iter().take(100)
		{
			println!("{term} => {freq}");
		}

	}
	//println!("{buffer}", buffer = read_whole_xml_file(file_path).expect("TODO"));
	Ok(())
}