fn main() -> Result<(), Box<dyn std::error::Error>> {
	//ask for name
	let name = cli_prompt_helper::prompt_str("name: ")?;
	println!("hi, {name}");

	//ask for age as integer
	let age: u32 = cli_prompt_helper::prompt_parse("age: ")?;
	println!("next year you will be {}", age + 1);

	//ask yes/no with default yes
	let proceed = cli_prompt_helper::prompt_yes_no("continue?", true)?;
	println!("proceed: {proceed}");
	Ok(())
}


