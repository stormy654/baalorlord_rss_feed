use std::fs::File;
use std::io::{Write,Read};
use indexmap::IndexSet;
fn main() {
    let url = "https://www.youtube.com/feeds/videos.xml?channel_id=UC1ig-JZyQoVpkOlyz9ODktg";
    let newf : String = ureq::get(url).call().unwrap().into_body().read_to_string().unwrap();

    let mut oldf = String::new();
    let path = "C:/Users/phili/code/baalorlord_rss_feed/baalorlord";
    File::open(path)
        .expect("couldnt find old file")
        .read_to_string(&mut oldf)
        .unwrap(); 

    // update the baalorlord file
    File::create(path).unwrap().write_all(&newf.clone().into_bytes()).unwrap();

    let oldh:IndexSet<&str> = oldf.lines().collect();
    let newh:IndexSet<&str> = newf.lines().collect();

    let diffs:Vec<&&str> = newh.difference(&oldh).collect();


     let vidtitles:Vec<&str> = diffs
         .iter().filter(|x| x.contains("<title>"))
         .filter_map(|x|{
             let startag = "<title>";
             let endtag = "</title>";
            let start = x.find(startag)? + startag.len();
            let end = x.find(endtag)?;
            Some(&x[start..end])
         }
             ).collect();
    
    let links :Vec<&str> = diffs 
         .iter().filter(|x| x.contains("<link"))
         .filter_map(|x|{
             let startag = "<link rel=\"alternate\" href=\"";
             let endtag = "\"/>";
            let start = x.find(startag)? + startag.len();
            let end = x.find(endtag)?;
            Some(&x[start..end])
         }
             ).collect();

    let news = {
        let mut v:Vec<(&str,&str)> = Vec::new();
        for (idx,i) in vidtitles.iter().enumerate() { 
            v.push((i,links[idx])); 
        } 
        v
    };

    File::create("C:/Users/phili/code/baalorlord_rss_feed/output").unwrap().write_all(news.iter().map(|(x,y)| format!("{x:?} :  {y:?}\n")).collect::<String>().as_bytes()).unwrap();
    for i in news { 
        println!("{:?}  :  {:?}",i.0,i.1);

    }

}
