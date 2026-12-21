/**
 * "Save to Job Tracker": a bookmark that reads the job posting on the page it is clicked on and opens the
 * tracker's new-application form with what it found.
 *
 * It has no rules for particular sites. Most job boards describe a posting in a standard block (schema.org
 * `JobPosting`), which gives the title, company, location, salary and text without guessing. Anywhere else it
 * reads what every page has: the heading, the title, the tags made for link previews and the main text.
 * Selected text wins over the text it finds. Nothing is sent anywhere but the tracker's own address.
 *
 * Some sites (Google's among them) forbid turning a string into HTML, so page text is read with `innerText`
 * and the parser is only tried, never relied on.
 */

/** Where the bookmark should open the form: behind the `#` for the browser-only build, a plain path otherwise. */
export function captureTarget(storage: 'server' | 'browser'): string {
    const { origin, pathname } = window.location;

    return storage === 'browser' ? `${origin}${pathname}#/applications/create?` : `${origin}/applications/create?`;
}

// Kept as text because it runs on other sites, far from this bundle. Keep it free of anything it does not define.
const READER = `
try{
const d=document;
const meta=n=>(d.querySelector('meta[property="'+n+'"],meta[name="'+n+'"]')||{}).content||'';
const tidy=v=>String(v||'').replace(/[ \\t\\u00a0]+\\n/g,'\\n').replace(/\\n{3,}/g,'\\n\\n').trim();
const line=v=>String(v||'').replace(/\\s+/g,' ').trim();
const named={amp:'&',lt:'<',gt:'>',quot:'"',apos:"'",nbsp:' ',ndash:'–',mdash:'—',rsquo:'’',lsquo:'‘',rdquo:'”',ldquo:'“',bull:'•',euro:'€',pound:'£'};
const decode=v=>v.replace(/&(#x?[0-9a-f]+|[a-z]+);/gi,(all,code)=>{
  if(code[0]!=='#')return named[code.toLowerCase()]||all;
  const n=code[1].toLowerCase()==='x'?parseInt(code.slice(2),16):Number(code.slice(1));
  return n<1114112?String.fromCodePoint(n):all;
});
const parse=h=>{
  try{return new DOMParser().parseFromString(h,'text/html').body.textContent||''}
  catch(e){return decode(h.replace(/<[^>]*>/g,''))}
};
const text=h=>{
  const html=String(h||'').replace(/<(br|\\/p|\\/li|\\/h\\d|\\/div)[^>]*>/gi,'\\n').replace(/<li[^>]*>/gi,'- ');
  const out=parse(html);
  return /<\\/(p|li|ul|div)>/i.test(out)?text(out):tidy(out);
};
let post=null;
const walk=o=>{
  if(!o||post)return;
  if(Array.isArray(o)){o.forEach(walk);return}
  if(typeof o!=='object')return;
  const type=[].concat(o['@type']||[]);
  if(type.includes('JobPosting')){post=o;return}
  walk(o['@graph']);
};
d.querySelectorAll('script[type="application/ld+json"]').forEach(s=>{try{walk(JSON.parse(s.textContent))}catch(e){}});
const frame=!post&&[...d.querySelectorAll('iframe[src^="http"]')].find(f=>{
  const src=new URL(f.src);
  return src.origin!==location.origin&&f.offsetHeight>300&&/job|career|apply|greenhouse|lever|ashby|workable/i.test(src.hostname+src.pathname);
});
if(frame){
  alert('This posting is shown in a frame the bookmark cannot read. It opens by itself next: click the bookmark again there.');
  const posting=new URL(frame.src);
  posting.searchParams.delete('validityToken');
  location.href=posting.href;
  return;
}
const found={job_url:location.href,source:location.hostname.replace(/^www\\./,'')};
const selected=String(getSelection()||'').trim();
if(post){
  const org=post.hiringOrganization||{};
  found.position=text(post.title);
  found.company_name=typeof org==='string'?org:text(org.name);
  found.company_website=[].concat(org.sameAs||org.url||[])[0]||'';
  const places=[].concat(post.jobLocation||[]).map(l=>{
    const a=(l&&l.address)||{};
    if(typeof a==='string')return a;
    const c=a.addressCountry;
    return [a.addressLocality,a.addressRegion,(c&&c.name)||c].filter(Boolean).join(', ');
  }).filter(Boolean);
  found.location=[...new Set(places)].slice(0,4).join(' / ');
  if(/TELECOMMUTE/i.test(String(post.jobLocationType||'')))found.work_mode='remote';
  const pay=post.baseSalary;
  if(pay){
    const v=pay.value===undefined?pay:pay.value;
    const range=typeof v==='object'
      ?(v.minValue&&v.maxValue&&v.minValue!==v.maxValue?v.minValue+'–'+v.maxValue:(v.value||v.minValue||v.maxValue||''))
      :v;
    const unit=String((typeof v==='object'&&v.unitText)||'').toLowerCase();
    if(range)found.salary=[pay.currency||'',range,unit&&'per '+unit].filter(Boolean).join(' ');
  }
  found.job_description=selected||text(post.description);
}else{
  const shown=e=>tidy(e&&e.innerText);
  const all=q=>[...d.querySelectorAll(q)];
  const noise=/^(careers?|jobs?|job (application|opening|details|posting|board)|apply( now)?|application( form)?|home|linkedin|indeed|glassdoor|google (forms|docs)|lever|greenhouse|ashby|workable)$/i;
  const title=line(meta('og:title')||d.title);
  const heading=all('h1,[role="heading"][aria-level="1"]').map(e=>line(e.innerText)).find(v=>v&&v.length<150&&!noise.test(v))||'';
  const form=/^Job Application for (.+) at (.+)$/i.exec(line(d.title));
  const hiring=/^(.+?) hiring (.+?) in (.+?)(?: [|]|$)/i.exec(title);
  const parts=title.split(/ +[|–—·•-] +| +@ +| +at +/i).map(v=>line(v).replace(/ (job )?application( form)?$/i,'')).filter(v=>v&&!noise.test(v));
  const role=(form&&form[1])||(hiring&&hiring[2])||(heading&&((heading!==title&&title.includes(heading))||!parts[0])?heading:parts[0])||heading;
  const site=line(meta('og:site_name'));
  const other=parts.find(v=>!role.includes(v)&&!v.includes(role));
  found.position=role;
  found.company_name=(form&&form[2])||(hiring&&hiring[1])||(site&&!noise.test(site)?site:other);
  const place=all('[class*="location" i],[data-testid*="location" i],[itemprop="jobLocation"]').map(shown)
    .find(v=>v.length>1&&v.length<80&&!/\\n|[*?]|^location:?$/i.test(v));
  found.location=(hiring&&hiring[3])||place;
  const mode=/\\b(remote|hybrid)\\b/i.exec(role+' '+found.location);
  if(mode)found.work_mode=mode[1].toLowerCase();
  const body=['[itemprop="description"],[class*="description" i],[id*="description" i]','main,[role="main"],article','body']
    .map(q=>all(q).map(shown).sort((a,b)=>b.length-a.length)[0]||'')
    .find(v=>v.length>200);
  found.job_description=selected||body||meta('og:description')||meta('description');
}
const query=new URLSearchParams();
for(const key in found){
  const value=String(found[key]||'').trim().slice(0,key==='job_description'?4000:300);
  if(value)query.set(key,value);
}
open(target+query.toString(),'_blank');
}catch(e){alert('Job Tracker could not read this page: '+e.message)}
`;

export function bookmarklet(target: string): string {
    const code = READER.split('\n')
        .map((line) => line.trim())
        .join('');

    return `javascript:(()=>{const target=${JSON.stringify(target)};${code}})()`;
}
