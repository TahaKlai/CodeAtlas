use axum::{
    Json, Router,
    extract::{Path, Request, State},
    http::StatusCode as Code,
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
};
use codeatlas::{Progress, graph, scan_controlled};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, atomic::Ordering::Relaxed},
    time::Instant,
};
use tower_http::services::ServeDir;

#[derive(Default)]
struct App {
    cache: Arc<codeatlas::Cache>,
    roots: Mutex<Vec<PathBuf>>,
    job: Mutex<Option<Arc<Progress>>>,
}
type Shared = Arc<App>;
async fn projects(State(app): State<Shared>) -> Json<Value> {
    let roots = app.roots.lock().unwrap();
    Json(
        json!({"projects":roots.iter().map(|p|p.file_name().unwrap_or_default().to_string_lossy()).collect::<Vec<_>>(),"picker":cfg!(windows)}),
    )
}
#[cfg(windows)]
fn pick_folder() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Select a Java or TypeScript project for read-only analysis in CodeAtlas")
        .pick_folder()
}
#[cfg(not(windows))]
fn pick_folder() -> Option<PathBuf> {
    None
}
async fn select(State(app): State<Shared>) -> Result<Json<usize>, Code> {
    if !cfg!(windows) {
        return Err(Code::NOT_IMPLEMENTED);
    }
    let _task = begin(&app)?;
    let p = tokio::task::spawn_blocking(pick_folder)
        .await
        .map_err(|_| Code::INTERNAL_SERVER_ERROR)?
        .ok_or(Code::CONFLICT)?;
    let path = p.to_string_lossy();
    if path.starts_with(r"\\") || p.parent().is_none() || p.is_symlink() || !p.is_dir() {
        return Err(Code::BAD_REQUEST);
    }
    let mut roots = app.roots.lock().unwrap();
    if let Some(i) = roots.iter().position(|r| r == &p) {
        return Ok(Json(i));
    }
    roots.push(p);
    Ok(Json(roots.len() - 1))
}
struct Job(Shared, Arc<Progress>);
impl Drop for Job {
    fn drop(&mut self) {
        *self.0.job.lock().unwrap() = None
    }
}
fn begin(app: &Shared) -> Result<Job, Code> {
    let mut slot = app.job.lock().unwrap();
    if slot.is_some() {
        return Err(Code::TOO_MANY_REQUESTS);
    }
    let progress = Arc::new(Progress {
        cache: Some(app.cache.clone()),
        ..Default::default()
    });
    *slot = Some(progress.clone());
    Ok(Job(app.clone(), progress))
}
async fn progress(State(app): State<Shared>) -> Json<Value> {
    Json(
        app.job
            .lock()
            .unwrap()
            .as_ref()
            .map(|p| json!({"total":p.total.load(Relaxed),"processed":p.done.load(Relaxed)}))
            .unwrap_or(Value::Null),
    )
}
async fn cancel(State(app): State<Shared>) {
    if let Some(p) = app.job.lock().unwrap().as_ref() {
        p.stop.store(true, Relaxed)
    }
}
async fn analyze(State(app): State<Shared>, Path(id): Path<usize>) -> Result<Json<Value>, Code> {
    let path = app
        .roots
        .lock()
        .unwrap()
        .get(id)
        .cloned()
        .ok_or(Code::NOT_FOUND)?;
    let job = begin(&app)?;
    tokio::task::spawn_blocking(move || run(job, path))
        .await
        .map_err(|_| Code::INTERNAL_SERVER_ERROR)?
}
fn run(job: Job, path: PathBuf) -> Result<Json<Value>, Code> {
    let start = Instant::now();
    let p = &job.1;
    let result = scan_controlled(&path, &[], &[], 2097152, false, p);
    if p.stop.load(Relaxed) {
        return Err(Code::CONFLICT);
    }
    let (units, warnings) = result.map_err(|_| Code::UNPROCESSABLE_ENTITY)?;
    let g = graph::build(&units);
    let cycles: Vec<_> = graph::tarjan(&g.dependencies)
        .into_iter()
        .filter(|c| c.len() > 1)
        .collect();
    Ok(Json(
        json!({"reused":p.reused.load(Relaxed),"summary":codeatlas::metrics::summarize(&units,&g),"files":units,"warnings":warnings,"graph":g,"cycles":cycles,"ms":start.elapsed().as_secs_f64()*1000.}),
    ))
}
async fn history(
    State(app): State<Shared>,
    Path((id, rev)): Path<(usize, String)>,
) -> Result<Json<Value>, Code> {
    let path = app
        .roots
        .lock()
        .unwrap()
        .get(id)
        .cloned()
        .ok_or(Code::NOT_FOUND)?;
    let job = begin(&app)?;
    tokio::task::spawn_blocking(move || {
        let _guard = &job;
        if rev == "list" {
            codeatlas::history::revisions(&path).map(|r| Json(json!(r)))
        } else {
            codeatlas::history::snapshot(&path, &rev, &job.1).map(|r| Json(json!(r)))
        }
        .map_err(|_| Code::UNPROCESSABLE_ENTITY)
    })
    .await
    .map_err(|_| Code::INTERNAL_SERVER_ERROR)?
}
pub async fn serve(root: PathBuf, port: u16, approved: Option<PathBuf>) -> std::io::Result<()> {
    let app = Arc::new(App::default());
    app.roots.lock().unwrap().extend(
        [
            root,
            PathBuf::from("examples/java-project"),
            PathBuf::from("examples/Dispatch"),
        ]
        .into_iter()
        .chain(approved),
    );
    let host = format!("127.0.0.1:{port}");
    let origin = format!("http://{host}");
    let listener = tokio::net::TcpListener::bind(&host).await?;
    let router=Router::new()
.route("/api/history/{id}/{rev}",post(history))
.route("/api/health",get(||async{Json(json!({"name":"CodeAtlas","pid":std::process::id()}))}))
.route("/api/projects",get(projects)).route("/api/select",post(select))
.route("/api/analyze/{id}",post(analyze)).route("/api/progress",get(progress)).route("/api/cancel",post(cancel))
.with_state(app).fallback_service(ServeDir::new("frontend/dist"))
.layer(middleware::from_fn(move|req:Request,next:Next|{
let valid=req.headers().get("host").is_some_and(|v|v==host.as_str())&&req.headers().get("origin").is_none_or(|v|v==origin.as_str())&&(!req.uri().path().starts_with("/api/")||req.uri().path()=="/api/health"||req.headers().get("x-codeatlas").is_some_and(|v|v=="local"));
async move{
if !valid{return Err(Code::FORBIDDEN)}
let mut res:Response=next.run(req).await;
res.headers_mut().insert("cache-control","no-store".parse().unwrap());
res.headers_mut().insert("content-security-policy","default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; frame-ancestors 'none'; object-src 'none'".parse().unwrap());
Ok(res)
}}));
    axum::serve(listener, router).await
}
