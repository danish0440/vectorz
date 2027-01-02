fn run(app: &mut VectorzApp, id: &str, p: Value) -> Value {
    app.session.execute(id, &p).unwrap()
}
