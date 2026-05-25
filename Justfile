
alias b := build
alias r := run
alias w := web
alias bw := build_web

#run game with dynamic linking
run:
  cargo run --features bevy/dynamic_linking --features dev

#compile with optimization
build:
  cargo b -r 

#run in web 
web:
  bevy run web --open --host 0.0.0.0

#build for web and make the bundle
build_web:
  bevy build web --wasm-opt true -b

#bundle the game for web release
bundle_web: build_web
  mkdir public
  cp -r target/bevy_web/web/basket_game/ public/
