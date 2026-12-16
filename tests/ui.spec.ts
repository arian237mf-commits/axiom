import {test,expect,type Page} from '@playwright/test'
import {spawn} from 'node:child_process'
import {createInterface} from 'node:readline'
import type {Command} from '../src/contracts/api'
async function boot(page:Page,path='settings'){
 const processHandle=spawn('src-tauri/target/debug/harness',[],{stdio:['pipe','pipe','inherit']})
 page.on('close',()=>processHandle.kill())
 const queue:((r:any)=>void)[]=[]
 createInterface({input:processHandle.stdout}).on('line',l=>queue.shift()?.(JSON.parse(l)))
 await page.exposeFunction('callRust',(r:Command)=>new Promise(resolve=>{queue.push(resolve);processHandle.stdin.write(JSON.stringify(r)+'\n')}))
 await page.addInitScript(()=>{const w=window as any;w.__TAURI_INTERNALS__={invoke:async(cmd:string,x:any)=>{if(cmd!=='dispatch')throw Error(cmd);const r=await w.callRust(x.request);if(r.Err)throw r.Err;return r.Ok}}})
 await page.goto('/#/'+path)
}
test('foundation',async({page})=>{
 await boot(page)
 await expect(page.locator('html')).toHaveAttribute('dir','rtl')
 await page.getByLabel('زبان').selectOption('en');await page.getByText('ذخیره',{exact:true}).click()
 await expect(page.locator('html')).toHaveAttribute('dir','ltr')
 await page.getByText('Add',{exact:true}).first().click()
 await page.getByLabel('Title *').fill('ریاضیات')
 await page.getByRole('dialog').getByText('Save').click()
 await expect(page.getByText('ریاضیات').first()).toBeVisible()
 await page.reload();await expect(page.getByText('ریاضیات').first()).toBeVisible()
})
test('annual draft',async({page})=>{
 await boot(page,'goals')
 await page.getByText('ذخیره پیش‌نویس').click()
 await page.getByText('پیش‌نمایش',{exact:true}).click()
 await expect(page.getByText('اعتبارسنجی پیش از انتشار')).toBeVisible()
 await page.getByText('نقشه زندگی').click();await expect(page.getByText('اکنون',{exact:false})).toBeVisible()
})
test('task to persisted completion',async({page})=>{
 await boot(page,'today')
 await page.getByText('افزودن',{exact:true}).first().click()
 await page.getByLabel('عنوان *').fill('حد و پیوستگی')
 await page.getByRole('dialog').getByText('ذخیره',{exact:true}).click()
 await page.getByText('✓ انجام شد').click();await page.getByText('بازگشایی').waitFor()
 await page.reload();await expect(page.getByText('بازگشایی')).toBeVisible()
})
test('focus and quick capture',async({page})=>{
 await boot(page,'focus')
 await page.getByText('شروع تمرکز').click()
 await expect(page.getByText('مکث')).toBeVisible()
 await page.getByText('+ صندوق ایده').click()
 await page.getByLabel('عنوان *').fill('ایده‌ی نو')
 await page.getByRole('dialog').getByText('ذخیره',{exact:true}).click()
 await page.waitForTimeout(1100)
 await page.getByText('پایان جلسه',{exact:true}).click()
 await expect(page.getByText('شروع تمرکز')).toBeVisible()
})
test('empty dashboard and all routes',async({page})=>{
test.setTimeout(60000)
const errors:string[]=[];page.on('pageerror',e=>errors.push(e.message))
await boot(page,'dashboard')
await expect(page.getByText('ساخت برنامه سالانه')).toBeVisible()
await page.evaluate(()=>document.fonts.ready)
await page.screenshot({path:'test-results/dashboard.png'})
expect(await page.locator('nav a').count()).toBe(17)
for(const width of [1024,1366]){await page.setViewportSize({width,height:width===1024?720:768})
for(const link of await page.locator('nav a').all()){
await link.click();await expect(page.locator('main>h1')).toHaveText((await link.getAttribute('title'))!)
await expect(page.locator('main section').first()).toBeVisible()
await expect(page.getByRole('alert')).toHaveCount(0)
expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBeTruthy()
}}
expect(errors).toEqual([])
})
test('keyboard Persian capture and search',async({page})=>{
await boot(page,'dashboard');await page.locator('main section').first().waitFor()
await page.keyboard.press('Control+n');await page.getByRole('dialog').getByLabel('عنوان').fill('كتاب ١۲');await page.keyboard.press('Enter')
await expect(page.getByRole('dialog')).toHaveCount(0);await page.keyboard.press('Control+k');await page.getByRole('dialog').getByLabel('عنوان').fill('کتاب 12')
await expect(page.getByRole('dialog').getByText('كتاب ١۲',{exact:false})).toBeVisible()
})
