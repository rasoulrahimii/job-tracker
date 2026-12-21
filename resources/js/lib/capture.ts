/**
 * "Save to Job Tracker": a bookmark that reads the job posting on the page it is clicked on and opens the
 * tracker's new-application form with what it found.
 *
 * Most job boards describe a posting in a standard block of JSON (schema.org `JobPosting`), which gives the
 * title, company, location, salary and text without guessing. Without one, the page title, the address and
 * any text the person selected are used instead. Nothing is sent anywhere but the tracker's own address.
 */

/** Where the bookmark should open the form: behind the `#` for the browser-only build, a plain path otherwise. */
export function captureTarget(storage: 'server' | 'browser'): string {
    const { origin, pathname } = window.location;

    return storage === 'browser' ? `${origin}${pathname}#/applications/create?` : `${origin}/applications/create?`;
}

// Kept as text because it runs on other sites, far from this bundle. Keep it free of anything it does not define.
const READER = `
const d=document;
const meta=n=>(d.querySelector('meta[property="'+n+'"],meta[name="'+n+'"]')||{}).content||'';
const text=h=>{
  const html=String(h||'').replace(/<(br|\\/p|\\/li|\\/h\\d|\\/div)[^>]*>/gi,'\\n').replace(/<li[^>]*>/gi,'- ');
  const body=new DOMParser().parseFromString(html,'text/html').body;
  return (body.textContent||'').replace(/[ \\t]+\\n/g,'\\n').replace(/\\n{3,}/g,'\\n\\n').trim();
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
  found.position=meta('og:title')||d.title;
  found.company_name=meta('og:site_name');
  found.job_description=selected;
}
const query=new URLSearchParams();
for(const key in found){
  const value=String(found[key]||'').trim().slice(0,key==='job_description'?4000:300);
  if(value)query.set(key,value);
}
open(target+query.toString(),'_blank');
`;

export function bookmarklet(target: string): string {
    const code = READER.split('\n')
        .map((line) => line.trim())
        .join('');

    return `javascript:(()=>{const target=${JSON.stringify(target)};${code}})()`;
}
