fn main() { game::hp::main::Main::main(&rt::Arr::from_vec(std::env::args().skip(1).filter(|a| !a.starts_with("-D")).map(rt::Str::from).collect())) }
