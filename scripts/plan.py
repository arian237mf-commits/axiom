import json
from pathlib import Path
def obj(spec):
 props={};req=[]
 for t in spec.split():
  name,_,k=t.partition(':')
  if name.endswith('!'):name=name[:-1];req.append(name)
  v={'type':'string','minLength':1,'maxLength':16384}
  if k=='date':v={'type':'string','format':'date'}
  elif k in ['int','bp','positive']:v={'type':'integer','minimum':int(k=='positive'),'maximum':10000 if k=='bp' else 1000000}
  elif k=='number':v={'type':'number'}
  elif k=='metrics':v=arr('title! type!:quantity|count|checkpoint|assessment|manual baseline:number target:number unit weight:positive evidence_required')
  elif '|' in k:v={'type':'string','enum':k.split('|')}
  if name not in req:v['type']=[v['type'],'null']
  props[name]=v
 return {'type':'object','properties':props,'required':req,'additionalProperties':False}
def arr(s):return {'type':'array','items':obj('key! '+s),'maxItems':10000}
cols=dict(areas='title! allocation_bp!:bp color',goals='area_key! parent_key title! why due_date:date priority:normal|low|high|critical weight:positive metrics:metrics',milestones='goal_key! title! due_date:date weight:positive evidence_required metrics:metrics',goal_dependencies='prerequisite_key! goal_key! reason',periods='title! kind!:quarterly|monthly|weekly goal_key start_date!:date end_date!:date minutes:int outcome',knowledge_nodes='area_key title! why course_scope_key chapter',knowledge_edges='from_key! to_key! edge_type!:prerequisite|part_of|related|application|generalizes',resources='title! kind!:book|paper|course|link|file|video author uri doi bookmark',task_templates='title! area_key goal_key estimated_minutes:positive due_date:date next_action',capacity_profiles='weekday!:int start! end! daily_cap_minutes:int reserve_bp:bp',calendar_events='title! start_date!:date end_date:date start! end! timezone!',seasons='title! start_date!:date end_date!:date')
props={'schema_version':{'const':1},'kind':{'const':'axiom.plan'},'plan':obj('title! start_date:date end_date:date status!:draft|draft weekly_minutes:int assessment why exam_period')}
for name,spec in cols.items():props[name]=arr(spec)
for section in ['goals','milestones']:
 props[section]['items']['properties']['status']={'type':['string','null'],'enum':['active','paused','completed','archived',None]}
props['plan']['properties']['status']['enum']=['draft']
schema={'$schema':'https://json-schema.org/draft/2020-12/schema','type':'object','additionalProperties':False,'properties':props,'required':[x for x in props if x not in ('seasons','goal_dependencies','periods')]}
template=dict(schema_version=1,kind='axiom.plan',plan=dict(title='برنامه سال اول',status='draft',start_date=None,end_date=None),**{k:[] for k in cols})
for k,t,b in zip(['math','ai','en','ar'],['ریاضیات و کنکور','هوش مصنوعی و محاسبات','انگلیسی','عربی'],[5500,2000,1500,1000]):
 template['areas'].append(dict(title=t,key=k,allocation_bp=b))
for k,titles in [('math','جبر خطی،حساب چندمتغیره،آنالیز،احتمال و آمار،معادلات،بهینه‌سازی،عددی،گراف'),('ai','Python / NumPy،رگرسیون،گرادیان،یادگیری آماری،شبکه عصبی پایه،پروژه کوچک')]:
 for i,t in enumerate(titles.split('،')):template['knowledge_nodes'].append(dict(key=k+str(i),area_key=k,title=t))
for f,d in [('plan-import.schema',schema),('plan-template',template)]:Path('schemas/'+f+'.json').write_text(json.dumps(d,ensure_ascii=False,indent=2))

