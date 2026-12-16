import {useState} from 'react'
import {useApp,Field,type Row} from '../app/context'
import {Records} from '../components/Records'
const fields:Record<string,string>={locale:'fa|en',timezone:'text',display_name:'text',calendar:'persian|gregory',theme:'light|dark',week_start:'int',font_size:'int',reduced_motion:'bool'}
export function Settings(){const {prefs,tr,run}=useApp();const [d,set]=useState<Row>({locale:'fa',timezone:Intl.DateTimeFormat().resolvedOptions().timeZone,theme:'light',calendar:'persian',week_start:6,font_size:15,...prefs})
return <><section><h2>{tr('ترجیحات','Preferences')}</h2><form className="form" onSubmit={e=>{e.preventDefault();void run('settings',d)}}>{Object.entries(fields).map(([k,kind])=><Field key={k} name={k} kind={kind} value={d[k]} required={['locale','timezone'].includes(k)} onChange={x=>set({...d,[k]:x})}/>)}<footer><button className="primary">{tr('ذخیره','Save')}</button></footer></form></section><Records t="life_areas"/></>}
