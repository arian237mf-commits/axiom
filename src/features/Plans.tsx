import {useState} from 'react'
import {useApp,Field,type Row} from '../app/context'
import schema from '../../schemas/plan-import.schema.json'
import template from '../../schemas/plan-template.json'
import {Records} from '../components/Records'
import {download,Upload} from '../components/Files'
const specs:Row=schema.properties
const pages=Object.keys(specs).slice(2)
const percent=(x:number|null)=>x==null?'—':Math.round(x*100)+'%'
function diff(a:Row,b:Row){return pages.filter(k=>JSON.stringify(a?.[k])!==JSON.stringify(b?.[k])).map(k=><details key={k}><summary>{k}</summary><div className="grid"><pre>{JSON.stringify(a?.[k],null,2)}</pre><pre>{JSON.stringify(b?.[k],null,2)}</pre></div></details>)}
export function Goals(){const {state}=useApp();return state.strategy?<Wizard/>:null}
function Wizard(){
const {state,l,tr,run,notify}=useApp(),{draft,versions,changes,scores,active}=state.strategy
const [doc,set]=useState<Row>(()=>structuredClone(draft||template)),[page,step]=useState('plan'),[verified,verify]=useState('')
const [reason,setReason]=useState(''),[impact,cost]=useState(''),[evidence,attach]=useState('')
const entries:Row[]=page==='plan'?[doc.plan]:doc[page]||[]
function refresh(){set({...doc})}
function add(a:Row[]){a.push({key:crypto.randomUUID()});refresh()}
function edit(a:Row[],definition:Row,nested=false):React.ReactNode{return a.map((r,i)=><article key={r.key||i} draggable={page!=='plan'&&!nested} onDragStart={e=>e.dataTransfer.setData('text/plain',String(i))} onDragOver={e=>e.preventDefault()} onDrop={e=>{e.preventDefault();const j=Number(e.dataTransfer.getData('text/plain'));if(a[j]){a.splice(i,0,...a.splice(j,1));refresh()}}}>
<div className="form">{Object.entries<Row>(definition.properties).filter(([k])=>!['key','status','metrics'].includes(k)).map(([k,f])=>{
 const links:Row={area_key:doc.areas,goal_key:doc.goals,parent_key:doc.goals,from_key:doc.knowledge_nodes,to_key:doc.knowledge_nodes}
 const type=f.type[0]&&Array.isArray(f.type)?f.type[0]:f.type
 const kind=f.enum?.join('|')||f.format||({integer:'int',number:'number'} as Row)[type]||(['start','end'].includes(k)?'time':'text')
 return links[k]?<label key={k}>{l(k)}<select value={r[k]||''} onChange={e=>{r[k]=e.target.value||null;refresh()}}><option value="">—</option>{links[k].filter((x:Row)=>x!==r).map((x:Row)=><option key={x.key} value={x.key}>{x.title}</option>)}</select></label>:<Field key={k} name={k} kind={kind} value={r[k]} required={definition.required.includes(k)} onChange={v=>{r[k]=v;if(k==='start_date'&&page==='plan'&&v){const d=new Date(v+'T12:00Z'),m=d.getUTCMonth();d.setUTCFullYear(d.getUTCFullYear()+1);if(d.getUTCMonth()!==m)d.setUTCDate(0);d.setUTCDate(d.getUTCDate()-1);r.end_date=d.toISOString().slice(0,10)}refresh()}}/>
})}</div>
{page==='goals'&&!nested&&<><h3>{l('metrics')}</h3>{edit(r.metrics||[],definition.properties.metrics.items,true)}<button onClick={()=>add(r.metrics??=[])}>+ {l('metrics')}</button></>}
{page!=='plan'&&<button onClick={()=>{a.splice(i,1);refresh()}}>{tr('حذف از پیش‌نویس','Remove from draft')}</button>}</article>)}
const serialized=JSON.stringify(doc),saved=JSON.stringify(draft)===serialized
const published=active?JSON.parse(versions[0].snapshot_json):{}
return <><section><div className="line"><h2>{doc.plan.title}</h2><span className="badge">{tr('پیش‌نویس','Draft')} · {doc.areas.reduce((s:number,r:Row)=>s+(r.allocation_bp||0),0)/100}%</span>
<button className="primary push" onClick={()=>run('draft',{doc})}>{tr('ذخیره پیش‌نویس','Save draft')}</button></div>
<p>{tr('روز اول · وضعیت و ظرفیت  /  روز دوم · اهداف و منابع  /  ۱۴ روز تنظیم ظرفیت  /  بازبینی فصلی','Day 1 · capacity and assessment / Day 2 · goals and resources / 14 days of calibration / Quarterly review')}</p>
<div className="line">{pages.concat('preview').map(k=><button key={k} className={k===page?'chosen':''} onClick={()=>step(k)}>{l(k)}</button>)}</div>
{page!=='preview'?<>{edit(entries,specs[page].items||specs[page])}{page!=='plan'&&<button onClick={()=>{doc[page]??=[];add(doc[page])}}>+ {l(page)}</button>}</>:<>
{diff(published,doc)}
<button onClick={async()=>{if(await run('validate_plan',{doc,publish:true},true))verify(serialized)}}>{tr('اعتبارسنجی پیش از انتشار','Validate for publication')}</button>
{verified===serialized&&(saved?(active?<><Field name="reason" value={reason} onChange={setReason}/><Field name="impact" value={impact} onChange={cost}/><Field name="evidence" value={evidence} onChange={attach}/><button onClick={()=>run('request_change',{reason,impact,evidence})}>{tr('درخواست تغییر','Request change')}</button></>:<button className="primary" onClick={async()=>await confirm(tr('نسخه منتشر شود؟','Publish version?'))&&run('publish')}>{tr('انتشار','Publish')}</button>):<p>{tr('ابتدا پیش‌نویس را ذخیره کنید','Save the draft first')}</p>)}</>}
</section>
<section><div className="line"><Upload label={tr('پیش‌نمایش وارد کردن','Preview import')} accept=".json" read={async text=>{try{const v=JSON.parse(text);if(await run('validate_plan',{doc:v},true)){set(v);step('preview')}}catch{notify('JSON')}}}/>
{[['plan-template',template],['plan-import.schema',schema],['annual-plan',doc]].map(([k,v])=><button key={String(k)} onClick={()=>download(k+'.json',v)}>{String(k)} ↓</button>)}</div></section>
{scores.length>0&&<section><h2>{l('goals')}</h2>{scores.map((x:Row)=><article key={x.goal.id}>{x.goal.title} · {percent(x.value)} · {tr('پوشش معیارها','Metric coverage')} {percent(x.coverage)}</article>)}</section>}
{changes.map((c:Row)=><section key={c.id}><strong>{c.reason} · {l(c.status)}</strong>{diff(published,JSON.parse(c.patch_json))}
<p>{c.evidence} · {c.impact_json} · {new Date(c.effective_after_ms).toLocaleString()}</p>
{c.status==='pending'&&<div className="line">{['approved','rejected','cancelled'].map(decision=><button key={decision} onClick={async()=>{const override=decision==='approved'&&state.now<c.effective_after_ms;if(!override||await confirm(tr('مهلت انتظار نادیده گرفته شود؟','Override waiting period?')))void run('decide',{id:c.id,decision,override})}}>{l(decision)}</button>)}</div>}
{c.status==='approved'&&<button onClick={()=>run('apply',{id:c.id})}>{tr('اعمال و انتشار','Apply and publish')}</button>}</section>)}
{versions.map((v:Row)=><section key={v.id}><h2>V{v.version_no}</h2><code>{v.snapshot_hash}</code>{diff(published,JSON.parse(v.snapshot_json))}<button onClick={()=>{set(JSON.parse(v.snapshot_json));step('preview')}}>{tr('کپی در ویرایشگر','Clone into editor')}</button></section>)}
{active&&<><Records t="metric_observations"/><Records t="goal_knowledge_links"/></>}</>}
export function Roadmap(){const {rows,fmt,tr,go}=useApp();const [zoom,set]=useState(4)
return <><section><div className="line">{[1,4,12].map((z,i)=><button key={z} className={z===zoom?'chosen':''} onClick={()=>set(z)}>{tr(['سال','فصل','ماه'][i],['Year','Quarter','Month'][i])}</button>)}</div>
<article>◉ {tr('اکنون','Now')}</article>{[...rows('visions')].sort((a,b)=>(a.horizon_start||'Z').localeCompare(b.horizon_start||'Z')).map(v=><details key={v.id} style={{paddingBlock:zoom*2,borderInlineStart:'3px solid var(--accent)',paddingInlineStart:20}}><summary>{v.horizon_start?fmt(v.horizon_start):'TBD'} · {v.title} · {v.scenario}</summary>{[v.why,v.risk,v.outputs,v.next_action].join(' · ')}<button onClick={()=>go('goals')}>{tr('اهداف','Goals')}</button></details>)}</section><Records t="visions"/></>}
